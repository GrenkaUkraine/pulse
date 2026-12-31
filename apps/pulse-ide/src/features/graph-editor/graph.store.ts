import { applyEdgeChanges, applyNodeChanges } from "@xyflow/react";
import { create } from "zustand";
import { useCatalogStore } from "../node-catalog/catalog.store";
import type { GraphFragment, GraphSnapshot } from "./graph.api";
import { createProjectActions } from "./state/project";
import {
	createGraphRequests,
	createGraphSession,
	flushChanges,
	waitForRequests,
} from "./state/requests";
import { snapshotState } from "./state/snapshot";
import type { GraphAccess, GraphState } from "./state/types";

const session = createGraphSession();
export function waitForGraphActions(): Promise<void> {
	return waitForRequests(session);
}
export function flushGraphChanges(): Promise<boolean> {
	return flushChanges(useGraphStore, session);
}

export function readGraphFragment(
	graphId: string,
	nodeIds: ReadonlySet<string>,
): GraphFragment | undefined {
	const snapshot = session.latestSnapshot;
	if (snapshot?.id !== graphId) return;
	return {
		nodes: snapshot.nodes.filter((node) => nodeIds.has(node.id)),
		edges: snapshot.edges.filter(
			(edge) => nodeIds.has(edge.source) && nodeIds.has(edge.target),
		),
	};
}

export const useGraphStore = create<GraphState>((set, get) => {
	const access: GraphAccess = { setState: set, getState: get };
	const applySnapshot = (snapshot: GraphSnapshot) => {
		const next = snapshotState(
			snapshot,
			get(),
			useCatalogStore.getState().definitions,
			session,
		);
		session.latestSnapshot = snapshot;
		set(next);
	};
	return {
		variables: [],
		nodeDefinitions: [],
		selectedVariableId: null,
		selectVariable: (selectedVariableId) =>
			set((state) => ({
				selectedVariableId,
				...(selectedVariableId
					? {
							nodes: state.nodes.map((node) => ({ ...node, selected: false })),
							edges: state.edges.map((edge) => ({ ...edge, selected: false })),
						}
					: {}),
			})),
		graphId: null,
		snapshotRevision: 0,
		projectPath: null,
		openingProject: false,
		transitioning: false,
		dirty: false,
		diagnostics: [],
		saving: false,
		project: null,
		nodes: [],
		edges: [],
		comments: [],
		wirePointPreview: null,
		canUndo: false,
		canRedo: false,
		pending: 0,
		status: "idle",
		...createProjectActions(access, session, applySnapshot, () =>
			flushChanges(access, session),
		),
		...createGraphRequests(access, session, applySnapshot),
		onNodesChange(changes) {
			if (get().openingProject || get().transitioning) return;
			const localChanges = changes.filter(
				(change) =>
					change.type === "position" ||
					change.type === "dimensions" ||
					change.type === "select",
			);
			set({
				nodes: applyNodeChanges(localChanges, get().nodes),
				...(changes.some(
					(change) => change.type === "select" && change.selected,
				)
					? { selectedVariableId: null }
					: {}),
			});
			const ids = new Set(
				changes.flatMap((change) =>
					change.type === "position" && change.dragging !== true
						? [change.id]
						: [],
				),
			);
			const nodes = get()
				.nodes.filter((node) => ids.has(node.id))
				.map(({ id, position }) => ({ id, position }));
			if (nodes.length > 0) void get().mutate({ type: "moveNodes", nodes });
		},
		onEdgesChange(changes) {
			set({
				edges: applyEdgeChanges(
					changes.filter((change) => change.type === "select"),
					get().edges,
				),
			});
		},
	};
});
