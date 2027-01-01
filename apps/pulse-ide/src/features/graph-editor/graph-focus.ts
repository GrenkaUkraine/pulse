import { type FitView, useReactFlow, useStoreApi } from "@xyflow/react";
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
		selectedProjectItem: null,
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

export function useGraphNodePlacement() {
	const { getNodes, getViewport } = useReactFlow();
	const flow = useStoreApi();
	return () => {
		const { width, height } = flow.getState();
		if (width <= 0 || height <= 0) return null;
		const { x, y, zoom } = getViewport();
		const position = {
			x: (width / 2 - x) / zoom - 100,
			y: (height / 2 - y) / zoom - 40,
		};
		const nodes = getNodes();
		while (
			nodes.some(
				(node) =>
					Math.abs(node.position.x - position.x) < 24 &&
					Math.abs(node.position.y - position.y) < 24,
			)
		) {
			position.x += 32;
			position.y += 32;
		}
		return position;
	};
}
