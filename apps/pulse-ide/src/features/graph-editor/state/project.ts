import { message } from "@tauri-apps/plugin-dialog";
import { useCatalogStore } from "../../node-catalog/catalog.store";
import {
	closeProject,
	openProject,
	saveProject,
	selectSaveProjectFile,
} from "../../project/project.api";
import { recoverAtStartup } from "../../project/project.recovery";
import { useRecentProjectsStore } from "../../project/recent-projects.store";
import { type GraphSnapshot, getGraph, openRoutineGraph } from "../graph.api";
import type {
	ApplySnapshot,
	GraphAccess,
	GraphSession,
	GraphState,
} from "./types";

async function ensureCatalog(reload: boolean) {
	const catalog = useCatalogStore.getState();
	await catalog.loadCatalog(reload);
	const { status, error } = useCatalogStore.getState();
	if (status !== "ready") throw new Error(error ?? "Catalog is unavailable");
}

export function createProjectActions(
	access: GraphAccess,
	session: GraphSession,
	applySnapshot: ApplySnapshot,
	flushChanges: () => Promise<boolean>,
): Pick<
	GraphState,
	"loadGraph" | "openProject" | "closeProject" | "saveProject" | "openRoutine"
> {
	const { setState: set, getState: get } = access;
	function applyProjectSnapshot(snapshot: GraphSnapshot) {
		applySnapshot(snapshot);
		if (!snapshot.projectPath) return;
		try {
			useRecentProjectsStore.getState().rememberProject({
				path: snapshot.projectPath,
				name: snapshot.project.name,
			});
		} catch (reason) {
			console.error("Failed to record recent project:", reason);
		}
	}
	return {
		async openRoutine(id) {
			const state = get();
			if (
				!state.graphId ||
				state.status !== "ready" ||
				state.transitioning ||
				state.openingProject ||
				state.saving
			)
				return false;
			if (state.activeRoutine === id) return true;
			const committed = flushChanges();
			set({ transitioning: true });
			try {
				if (!(await committed)) return false;
				const snapshot = await openRoutineGraph(state.graphId, id);
				set({
					nodes: [],
					edges: [],
					selectedVariableId: null,
					selectedProjectItem: null,
					wirePointPreview: null,
				});
				applySnapshot(snapshot);
				return true;
			} catch (reason) {
				console.error("Failed to open function graph:", reason);
				return false;
			} finally {
				set({ transitioning: false });
			}
		},
		async loadGraph(reload = false) {
			if (!reload && (get().status === "loading" || get().status === "ready"))
				return;
			set({ status: "loading" });
			const job = session.queue.then(async () => {
				try {
					await ensureCatalog(reload);
					const recovered = reload ? undefined : await recoverAtStartup();
					if (recovered) await ensureCatalog(true);
					const snapshot = recovered ?? (await getGraph());
					if (reload) {
						session.pendingConnections.clear();
						session.pendingPositions.clear();
						session.confirmedIds.clear();
					}
					applyProjectSnapshot(snapshot);
				} catch (reason) {
					console.error("Failed to load graph:", reason);
					set({ status: "error" });
				}
			});
			session.queue = job;
			await job;
		},
		openProject(path) {
			if (get().openingProject) return Promise.resolve(false);
			set({ openingProject: true, status: "loading" });
			const job = session.queue.then(async () => {
				let opened = false;
				try {
					set({ status: "loading" });
					const snapshot = await openProject(path);
					opened = true;
					await ensureCatalog(true);
					session.pendingConnections.clear();
					session.pendingPositions.clear();
					session.confirmedIds.clear();
					set({ nodes: [], edges: [] });
					applyProjectSnapshot(snapshot);
					return true;
				} catch (reason) {
					console.error("Failed to open project:", reason);
					set({
						status: opened || !session.latestSnapshot ? "error" : "ready",
					});
					await message(`${path}\n\n${String(reason)}`, {
						title: "Unable to open project",
						kind: "error",
					}).catch(console.error);
					return false;
				} finally {
					set({ openingProject: false });
				}
			});
			session.queue = job;
			return job;
		},
		async closeProject() {
			try {
				const snapshot = await closeProject();
				session.pendingConnections.clear();
				session.pendingPositions.clear();
				session.confirmedIds.clear();
				set({ nodes: [], edges: [] });
				applySnapshot(snapshot);
				return true;
			} catch (error) {
				console.error("Failed to close project:", error);
				return false;
			}
		},
		async saveProject({ choosePath = false } = {}) {
			const { graphId, projectPath, project, status } = get();
			if (
				get().openingProject ||
				get().saving ||
				status !== "ready" ||
				!graphId ||
				!project
			)
				return false;
			set({ saving: true });
			try {
				if (!(await flushChanges())) return false;
				const path =
					choosePath || !projectPath
						? await selectSaveProjectFile(
								project.name,
								choosePath ? projectPath : undefined,
							)
						: undefined;
				if (path === null) return false;
				const job = session.queue.then(async () => {
					const snapshot = await saveProject(graphId, path);
					applyProjectSnapshot(snapshot);
					return true;
				});
				session.queue = job.catch(() => undefined);
				return await job;
			} catch (error) {
				console.error("Failed to save project:", error);
				await message(String(error), {
					title: "Unable to save project",
					kind: "error",
				}).catch(console.error);
				return false;
			} finally {
				set({ saving: false });
			}
		},
	};
}
