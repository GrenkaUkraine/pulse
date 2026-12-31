import type { GraphFragment } from "./graph.api";
import {
	readGraphFragment,
	useGraphStore,
	waitForGraphActions,
} from "./graph.store";

const pasteStep = 24;
let clipboard: GraphFragment | undefined;
let pasteOffset = pasteStep;

function editableGraph() {
	const state = useGraphStore.getState();
	if (
		state.graphId &&
		state.status === "ready" &&
		!state.openingProject &&
		!state.transitioning
	)
		return { ...state, graphId: state.graphId };
}

function isSameProject(graph: { graphId: string; projectPath: string | null }) {
	const current = editableGraph();
	return (
		current?.graphId === graph.graphId &&
		current.projectPath === graph.projectPath
	);
}

async function copySelection() {
	const graph = editableGraph();
	if (!graph) return;
	const nodeIds = new Set(
		graph.nodes.filter((node) => node.selected).map((node) => node.id),
	);
	if (!nodeIds.size) return;
	await waitForGraphActions();
	if (!isSameProject(graph)) return;
	const fragment = readGraphFragment(graph.graphId, nodeIds);
	if (fragment?.nodes.length) return { fragment, graph };
}

export async function copyGraphSelection(cut = false) {
	const result = await copySelection();
	if (!result) return;
	const { fragment, graph } = result;
	clipboard = fragment;
	pasteOffset = pasteStep;
	if (cut) {
		await graph.mutate({
			type: "deleteElements",
			nodeIds: fragment.nodes.map((node) => node.id),
			edgeIds: [],
		});
	}
}

async function insertFragment(
	fragment: GraphFragment,
	offset: number,
	graph: NonNullable<ReturnType<typeof editableGraph>>,
) {
	const nodeIds = new Map<string, string>();
	const nodes = fragment.nodes.map((node) => {
		const id = crypto.randomUUID();
		nodeIds.set(node.id, id);
		return {
			...node,
			id,
			position: { x: node.position.x + offset, y: node.position.y + offset },
		};
	});
	const edges = fragment.edges.map((edge) => {
		const source = nodeIds.get(edge.source);
		const target = nodeIds.get(edge.target);
		if (!source || !target)
			throw new Error("Clipboard connection has a missing node");
		return { ...edge, id: crypto.randomUUID(), source, target };
	});
	if (
		!(await graph.mutate({ type: "pasteElements", nodes, edges })) ||
		!isSameProject(graph)
	)
		return;
	const inserted = new Set(nodeIds.values());
	const state = useGraphStore.getState();
	useGraphStore.setState({
		selectedVariableId: null,
		nodes: state.nodes.map((node) => ({
			...node,
			selected: inserted.has(node.id),
		})),
		edges: state.edges.map((edge) => ({ ...edge, selected: false })),
	});
}

export async function pasteGraphSelection() {
	const graph = editableGraph();
	if (!graph) return;
	await waitForGraphActions();
	if (!clipboard || !isSameProject(graph)) return;
	const offset = pasteOffset;
	pasteOffset += pasteStep;
	await insertFragment(clipboard, offset, graph);
}

export async function duplicateGraphSelection() {
	const result = await copySelection();
	if (result) await insertFragment(result.fragment, pasteStep, result.graph);
}

export function setGraphSelection(selected: boolean) {
	const graph = editableGraph();
	if (!graph) return;
	useGraphStore.setState({
		selectedVariableId: null,
		nodes: graph.nodes.map((node) => ({ ...node, selected })),
		edges: graph.edges.map((edge) => ({ ...edge, selected })),
	});
}
