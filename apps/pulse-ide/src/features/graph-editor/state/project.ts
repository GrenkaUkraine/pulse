import { useCatalogStore } from "../../node-catalog/catalog.store";
import {
	closeProject,
	openProject,
	saveProject,
	selectSaveProjectFile,
} from "../../project/project.api";
import { getGraph } from "../graph.api";
import type {
	ApplySnapshot,
	GraphAccess,
	GraphSession,
	GraphState,
} from "./types";

export function createProjectActions(
	access: GraphAccess,
	session: GraphSession,
	applySnapshot: ApplySnapshot,
	flushChanges: () => Promise<boolean>,
): Pick<
	GraphState,
	"loadGraph" | "openProject" | "closeProject" | "saveProject"
> {
	const { setState: set, getState: get } = access;
	return {
		async loadGraph(reload = false) {
			if (!reload && (get().status === "loading" || get().status === "ready"))
				return;
			set({ status: "loading" });
			const job = session.queue.then(async () => {
				try {
					await useCatalogStore.getState().loadCatalog(reload);
					if (useCatalogStore.getState().status !== "ready") {
						throw new Error(
							useCatalogStore.getState().error ?? "Catalog is unavailable",
						);
					}
					const snapshot = await getGraph();
					if (reload) {
						session.pendingConnections.clear();
						session.pendingPositions.clear();
						session.confirmedIds.clear();
					}
					applySnapshot(snapshot);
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
					await useCatalogStore.getState().loadCatalog(true);
					if (useCatalogStore.getState().status !== "ready") {
						throw new Error(
							useCatalogStore.getState().error ?? "Catalog is unavailable",
						);
					}
					session.pendingConnections.clear();
					session.pendingPositions.clear();
					session.confirmedIds.clear();
					set({ nodes: [], edges: [] });
					applySnapshot(snapshot);
					return true;
				} catch (reason) {
					console.error("Failed to open project:", reason);
					set({
						status: opened || !session.latestSnapshot ? "error" : "ready",
					});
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
		async saveProject() {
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
				const path = projectPath
					? undefined
					: await selectSaveProjectFile(project.name);
				if (path === null) return false;
				const job = session.queue.then(async () => {
					const snapshot = await saveProject(graphId, path);
					applySnapshot(snapshot);
					return true;
				});
				session.queue = job.catch(() => undefined);
				return await job;
			} catch (error) {
				console.error("Failed to save project:", error);
				return false;
			} finally {
				set({ saving: false });
			}
		},
	};
}
