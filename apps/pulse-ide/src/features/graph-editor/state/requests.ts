import {
	useCatalogStore,
	variableNodeKey,
} from "../../node-catalog/catalog.store";
import { findNodePin, previewConnection } from "../connection-preview";
import { applyGraphAction, getGraph, type PulseEdgeType } from "../graph.api";
import type {
	ApplySnapshot,
	GraphAccess,
	GraphSession,
	GraphState,
} from "./types";

export function createGraphSession(): GraphSession {
	return {
		queue: Promise.resolve(),
		moveSequence: 0,
		latestSnapshot: undefined,
		queuedRequests: 0,
		failedRequests: 0,
		pendingConnections: new Map(),
		confirmedIds: new Map(),
		pendingPositions: new Map(),
	};
}

export async function waitForRequests(session: GraphSession): Promise<void> {
	let current: Promise<unknown>;
	do {
		current = session.queue;
		await current;
	} while (current !== session.queue);
}

export async function flushChanges(
	access: GraphAccess,
	session: GraphSession,
): Promise<boolean> {
	const failedBeforeFlush = session.failedRequests;
	const state = access.getState();
	const moving = state.nodes
		.filter((node) => node.dragging)
		.map(({ id, position }) => ({ id, position }));
	const commit = moving.length
		? state.mutate({ type: "moveNodes", nodes: moving })
		: Promise.resolve(true);
	if (moving.length)
		access.setState({
			nodes: state.nodes.map((node) =>
				node.dragging ? { ...node, dragging: false } : node,
			),
		});
	const committed = await commit;
	await waitForRequests(session);
	return committed && session.failedRequests === failedBeforeFlush;
}

export function createGraphRequests(
	access: GraphAccess,
	session: GraphSession,
	applySnapshot: ApplySnapshot,
): Pick<GraphState, "mutate"> {
	const { setState: set, getState: get } = access;
	return {
		mutate(action) {
			if (
				get().openingProject ||
				get().transitioning ||
				get().status !== "ready"
			)
				return Promise.resolve(false);
			if (
				(action.type === "undo" || action.type === "redo") &&
				(get().pending > 0 || get().nodes.some((node) => node.dragging))
			)
				return Promise.resolve(false);
			set({ pending: get().pending + 1 });
			const sequence = ++session.moveSequence;
			session.queuedRequests += 1;
			if (action.type === "connect") {
				const { nodes, edges } = get();
				const pin = findNodePin(
					nodes.find((node) => node.id === action.source),
					action.sourceHandle,
				);
				const edge: PulseEdgeType = {
					data: { pinType: pin?.dataType },
					id: crypto.randomUUID(),
					type: "pulse",
					source: action.source,
					sourceHandle: action.sourceHandle,
					target: action.target,
					targetHandle: action.targetHandle,
				};
				session.pendingConnections.set(sequence, edge);
				set({ edges: previewConnection(edges, edge, nodes) });
			}
			if (action.type === "moveNodes") {
				for (const node of action.nodes) {
					session.pendingPositions.set(node.id, {
						position: node.position,
						sequence,
					});
				}
			}
			function clearPendingMoves() {
				if (action.type !== "moveNodes") return;
				for (const node of action.nodes) {
					if (session.pendingPositions.get(node.id)?.sequence === sequence)
						session.pendingPositions.delete(node.id);
				}
			}
			const job = session.queue.then(async () => {
				try {
					let request = action;
					if (action.type === "deleteElements") {
						request = {
							...action,
							edgeIds: action.edgeIds.map(
								(id) => session.confirmedIds.get(id) ?? id,
							),
						};
					} else if (
						action.type === "disconnect" ||
						action.type === "addWirePoint"
					) {
						request = {
							...action,
							edgeId: session.confirmedIds.get(action.edgeId) ?? action.edgeId,
						};
					}
					const snapshot = await applyGraphAction(request);
					const pending = session.pendingConnections.get(sequence);
					if (pending) {
						const confirmed = snapshot.edges.find(
							(edge) =>
								edge.source === pending.source &&
								edge.sourceHandle === pending.sourceHandle &&
								edge.target === pending.target &&
								edge.targetHandle === pending.targetHandle,
						);
						if (confirmed) session.confirmedIds.set(pending.id, confirmed.id);
					}
					session.pendingConnections.delete(sequence);
					clearPendingMoves();
					applySnapshot(snapshot);
					const catalog = useCatalogStore.getState();
					if (action.type === "createNode") {
						catalog.rememberNode(action.typeId);
					} else if (action.type === "createVariableNode") {
						catalog.rememberNode(
							variableNodeKey(action.variableId, action.operation),
						);
					}

					return true;
				} catch (reason) {
					session.failedRequests += 1;
					session.pendingConnections.delete(sequence);
					clearPendingMoves();
					try {
						applySnapshot(await getGraph());
					} catch (recoveryError) {
						if (session.latestSnapshot) applySnapshot(session.latestSnapshot);
						console.error("Failed to refresh graph:", recoveryError);
						set({ status: "error" });
					}
					console.error("Graph action failed:", action, reason);
					return false;
				} finally {
					session.queuedRequests -= 1;
					set({ pending: get().pending - 1 });
					if (session.queuedRequests === 0) session.confirmedIds.clear();
				}
			});
			session.queue = job;
			return job;
		},
	};
}
