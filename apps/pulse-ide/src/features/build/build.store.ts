import { create } from "zustand";
import {
	isTaskRunning,
	type TaskSnapshot,
} from "../../shared/types/task.types";
import { useDeviceStore } from "../devices/device.store";
import { flushGraphChanges, useGraphStore } from "../graph-editor/graph.store";
import { useOutputStore } from "../output/output.store";
import { commitActiveInput } from "../project/project.inputs";
import {
	cancelProjectBuild,
	startProjectBuild,
	startProjectUpload,
} from "./build.api";

export type ProjectTaskKind = "build" | "upload";

interface TaskResult {
	snapshot: TaskSnapshot | null;
	error: string | null;
}

interface BuildState {
	selectedKind: ProjectTaskKind;
	results: Record<ProjectTaskKind, TaskResult>;
	select: (kind: ProjectTaskKind) => void;
	kind: ProjectTaskKind;
	snapshot: TaskSnapshot | null;
	starting: boolean;
	error: string | null;
	accept: (snapshot: TaskSnapshot) => void;
	start: (kind?: ProjectTaskKind) => Promise<boolean>;
	cancel: () => Promise<void>;
}

export const useBuildStore = create<BuildState>((set, get) => ({
	selectedKind: "build",
	results: {
		build: { snapshot: null, error: null },
		upload: { snapshot: null, error: null },
	},
	select: (selectedKind) => set({ selectedKind }),
	kind: "build",
	snapshot: null,
	starting: false,
	error: null,
	accept(snapshot) {
		if (snapshot.kind !== "build" && snapshot.kind !== "upload") return;
		const kind = snapshot.kind;
		set((state) => {
			const current = state.snapshot;
			if (
				current &&
				(current.generation > snapshot.generation ||
					(current.generation === snapshot.generation &&
						current.sequence > snapshot.sequence))
			)
				return state;
			return {
				snapshot,
				kind,
				error: null,
				results: { ...state.results, [kind]: { snapshot, error: null } },
			};
		});
	},
	async start(kind = "build") {
		if (get().starting || isTaskRunning(get().snapshot)) return false;
		set((state) => ({
			starting: true,
			kind,
			selectedKind: kind,
			error: null,
			snapshot: null,
			results: {
				...state.results,
				[kind]: { snapshot: null, error: null },
			},
		}));
		useOutputStore.getState().show("run");
		try {
			const graph = useGraphStore.getState();
			if (!(await commitActiveInput()))
				throw new Error("Cannot apply the edited field");
			if (
				graph.status !== "ready" ||
				graph.openingProject ||
				graph.transitioning ||
				!graph.graphId ||
				!graph.projectPath
			)
				throw new Error(
					`Create or open a project before ${kind === "upload" ? "uploading" : "building"}`,
				);
			let port: string | null = null;
			if (kind === "upload") {
				port = useDeviceStore.getState().selectedPort;
				await useDeviceStore.getState().refresh();
				const devices = useDeviceStore.getState();
				if (devices.status !== "ready")
					throw new Error(devices.error ?? "Serial ports are unavailable");
				if (!port || !devices.ports.some((item) => item.name === port))
					throw new Error("Select an available serial port before uploading");
			}
			const graphId = graph.graphId;
			const projectPath = graph.projectPath;
			function currentProject() {
				const current = useGraphStore.getState();
				if (
					current.status !== "ready" ||
					current.openingProject ||
					current.transitioning ||
					!current.graphId ||
					!current.projectPath
				)
					throw new Error("Project is unavailable");
				if (current.graphId !== graphId || current.projectPath !== projectPath)
					throw new Error("The active project has changed");
				return current;
			}

			currentProject();
			const committed = await flushGraphChanges();
			const current = currentProject();
			if (!committed) throw new Error("Cannot commit graph changes");
			if (current.diagnostics.length) {
				useOutputStore.getState().show("errors");
				return false;
			}
			if (kind === "upload") {
				if (!port) throw new Error("Upload port is unavailable");
				get().accept(await startProjectUpload(graphId, port));
			} else {
				get().accept(await startProjectBuild(graphId));
			}
			return true;
		} catch (reason) {
			console.error(`Failed to start ${kind}:`, reason);
			set((state) => ({
				error: String(reason),
				results: {
					...state.results,
					[kind]: { ...state.results[kind], error: String(reason) },
				},
			}));
			if (useGraphStore.getState().diagnostics.length)
				useOutputStore.getState().show("errors");
			return false;
		} finally {
			set({ starting: false });
		}
	},
	async cancel() {
		const snapshot = get().snapshot;
		if (
			!snapshot ||
			!isTaskRunning(snapshot) ||
			snapshot.status === "cancelling"
		)
			return;
		try {
			await cancelProjectBuild(snapshot.runId);
		} catch (reason) {
			console.error("Failed to cancel task:", reason);
		}
	},
}));
