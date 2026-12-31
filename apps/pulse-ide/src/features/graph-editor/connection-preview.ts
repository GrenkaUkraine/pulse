import type { Edge } from "@xyflow/react";
import type { PulseEdgeType } from "./graph.api";
import type { NodePinDefinition } from "./node.types";
import type { PulseNodeType } from "./PulseNode";

function getPinLimit(pin: NodePinDefinition): number {
	if (pin.maxConnections === null) return Infinity;
	const limit =
		pin.maxConnections ??
		((pin.direction === "input" && pin.dataType !== "execution") ||
		(pin.direction === "output" && pin.dataType === "execution")
			? 1
			: Infinity);
	if (limit === Infinity) return limit;
	return Number.isSafeInteger(limit) && limit >= 0 ? limit : 0;
}

export function canConnectPins(
	source: NodePinDefinition,
	target: NodePinDefinition,
) {
	return (
		source.direction === "output" &&
		target.direction === "input" &&
		source.dataType === target.dataType &&
		getPinLimit(source) > 0 &&
		getPinLimit(target) > 0
	);
}

export function findNodePin(
	node: PulseNodeType | undefined,
	pinId: string | null | undefined,
) {
	return node?.data.pins.find((pin) => pin.id === pinId);
}

export function getConnectionLimits(
	connection: Pick<Edge, "source" | "sourceHandle" | "target" | "targetHandle">,
	nodes: PulseNodeType[],
): { sourceLimit: number; targetLimit: number } | undefined {
	if (connection.source === connection.target) return undefined;
	const source = findNodePin(
		nodes.find((node) => node.id === connection.source),
		connection.sourceHandle,
	);
	const target = findNodePin(
		nodes.find((node) => node.id === connection.target),
		connection.targetHandle,
	);
	if (!source || !target || !canConnectPins(source, target)) return undefined;
	return { sourceLimit: getPinLimit(source), targetLimit: getPinLimit(target) };
}

export function previewConnection(
	edges: PulseEdgeType[],
	edge: PulseEdgeType,
	nodes: PulseNodeType[],
): PulseEdgeType[] {
	const limits = getConnectionLimits(edge, nodes);
	if (!limits) return edges;
	const { sourceLimit, targetLimit } = limits;
	if (
		edges.some(
			(current) =>
				current.source === edge.source &&
				current.sourceHandle === edge.sourceHandle &&
				current.target === edge.target &&
				current.targetHandle === edge.targetHandle,
		)
	)
		return edges;
	const incoming = edges.filter(
		(current) =>
			current.target === edge.target &&
			current.targetHandle === edge.targetHandle,
	);
	const removed = new Set(
		incoming
			.slice(0, Math.max(0, incoming.length + 1 - targetLimit))
			.map((current) => current.id),
	);
	const outgoing = edges.filter(
		(current) =>
			!removed.has(current.id) &&
			current.source === edge.source &&
			current.sourceHandle === edge.sourceHandle,
	);
	for (const current of outgoing.slice(
		0,
		Math.max(0, outgoing.length + 1 - sourceLimit),
	))
		removed.add(current.id);
	return [...edges.filter((current) => !removed.has(current.id)), edge];
}
