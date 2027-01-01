import {
	type FitView,
	useNodesInitialized,
	useReactFlow,
	useStoreApi,
} from "@xyflow/react";
import { useEffect } from "react";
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

export function useGraphFocusRequest(
	focusRequest: GraphFocusRequest | null,
	onFocusHandled: (request: GraphFocusRequest) => void,
) {
	const { fitView, viewportInitialized } = useReactFlow();
	const nodesInitialized = useNodesInitialized();
	const graphId = useGraphStore(
		(state) => state.activeRoutine ?? state.graphId,
	);
	const nodeCount = useGraphStore((state) => state.nodes.length);
	const status = useGraphStore((state) => state.status);

	useEffect(() => {
		if (!focusRequest || status !== "ready") return;
		if (focusRequest.graphId !== graphId || !nodeCount) {
			onFocusHandled(focusRequest);
			return;
		}
		if (!nodesInitialized || !viewportInitialized) return;
		const frame = requestAnimationFrame(() => {
			const current = useGraphStore.getState();
			if (
				(current.activeRoutine ?? current.graphId) !== focusRequest.graphId ||
				current.status !== "ready" ||
				current.openingProject ||
				current.transitioning
			) {
				onFocusHandled(focusRequest);
				return;
			}
			if (!focusGraphNodes(focusRequest.nodeIds, fitView)) {
				void fitView({ padding: 0.2, duration: 200 });
			}
			onFocusHandled(focusRequest);
		});
		return () => cancelAnimationFrame(frame);
	}, [
		fitView,
		focusRequest,
		graphId,
		nodeCount,
		nodesInitialized,
		onFocusHandled,
		status,
		viewportInitialized,
	]);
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
