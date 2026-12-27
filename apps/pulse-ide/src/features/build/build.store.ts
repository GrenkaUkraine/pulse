import { create } from "zustand";
import {
	isTaskRunning,
	type TaskSnapshot,
} from "../../shared/types/task.types";
import {
	useGraphStore,
	waitForGraphActions,
} from "../graph-editor/graph.store";
import { commitActiveInput } from "../project/project.actions";
import { cancelProjectBuild, startProjectBuild } from "./build.api";

interface BuildState {
	snapshot: TaskSnapshot | null;
	starting: boolean;
	error: string | null;
	revealSequence: number;
	accept: (snapshot: TaskSnapshot) => void;
	start: () => Promise<boolean>;
	cancel: () => Promise<void>;
}

export const useBuildStore = create<BuildState>((set, get) => ({
	snapshot: null,
	starting: false,
	error: null,
	revealSequence: 0,
	accept(snapshot) {
		if (snapshot.kind !== "build") return;
		set((state) => {
			const current = state.snapshot;
			if (
				current &&
				(current.generation > snapshot.generation ||
					(current.generation === snapshot.generation &&
						current.sequence > snapshot.sequence))
			)
				return state;
			return { snapshot, error: null };
		});
	},
	async start() {
		if (get().starting || isTaskRunning(get().snapshot)) return false;
		set({
			starting: true,
			error: null,
			snapshot: null,
			revealSequence: get().revealSequence + 1,
		});
		try {
			commitActiveInput();
			const graph = useGraphStore.getState();
			if (
				graph.status !== "ready" ||
				graph.openingProject ||
				!graph.projectPath
			)
				throw new Error("Create or open a project before building");
			const moving = graph.nodes
				.filter((node) => node.dragging)
				.map(({ id, position }) => ({ id, position }));
			if (
				moving.length &&
				!(await graph.mutate({ type: "moveNodes", nodes: moving }))
			)
				throw new Error("Cannot commit node positions before building");
			await waitForGraphActions();
			const current = useGraphStore.getState();
			if (
				current.status !== "ready" ||
				current.openingProject ||
				!current.graphId ||
				!current.projectPath
			)
				throw new Error("Project is unavailable");
			get().accept(await startProjectBuild(current.graphId));
			return true;
		} catch (reason) {
			console.error("Failed to start build:", reason);
			set({ error: String(reason) });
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
			console.error("Failed to cancel build:", reason);
		}
	},
}));
