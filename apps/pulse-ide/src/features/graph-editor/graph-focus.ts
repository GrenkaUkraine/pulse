import type { FitView } from "@xyflow/react";
import { useGraphStore } from "./graph.store";

export interface GraphFocusRequest {
	graphId: string;
	nodeIds: string[];
}

export function focusGraphNodes(ids: string[], fitView: FitView) {
	const state = useGraphStore.getState();
	if (state.status !== "ready" || state.openingProject || state.transitioning)
		return false;

	const requested = new Set(ids);
	const nodes = state.nodes.filter((node) => requested.has(node.id));
	if (!nodes.length) return false;

	useGraphStore.setState({
		selectedVariableId: null,
		nodes: state.nodes.map((node) => ({
			...node,
			selected: requested.has(node.id),
		})),
		edges: state.edges.map((edge) => ({ ...edge, selected: false })),
	});
	void fitView({
		nodes: nodes.map(({ id }) => ({ id })),
		padding: 0.5,
		maxZoom: 1.25,
		duration: 200,
	});
	return true;
}
