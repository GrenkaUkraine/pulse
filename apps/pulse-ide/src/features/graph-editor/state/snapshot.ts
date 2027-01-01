import { pinModeLabels } from "../../project/project.types";
import { findNodePin, previewConnection } from "../connection-preview";
import type { GraphSnapshot, PulseEdgeType } from "../graph.api";
import type { NodeDefinition } from "../node.types";
import type { PulseNodeType } from "../PulseNode";
import { resolveNodePins } from "../pin-groups";
import type { GraphSession, GraphState } from "./types";

export function snapshotState(
	snapshot: GraphSnapshot,
	previous: GraphState,
	definitions: NodeDefinition[],
	session: GraphSession,
): Partial<GraphState> {
	definitions = [
		...definitions,
		...snapshot.variableNodeDefinitions,
		...snapshot.routineNodeDefinitions,
	];
	const definitionsById = new Map<string, NodeDefinition>();
	for (const definition of definitions) {
		if (!definitionsById.has(definition.id))
			definitionsById.set(definition.id, definition);
	}
	const variablesById = new Map(
		snapshot.variables.map((variable) => [variable.id, variable]),
	);
	const scopeId = snapshot.activeRoutine ?? snapshot.id;
	const errorNodeIds = new Set(
		snapshot.diagnostics
			.filter((diagnostic) => diagnostic.graphId === scopeId)
			.flatMap((diagnostic) => diagnostic.nodeIds),
	);
	const existingNodes = new Map(previous.nodes.map((node) => [node.id, node]));
	const existingEdges = new Map(previous.edges.map((edge) => [edge.id, edge]));
	const pinOptions = snapshot.project.pins
		.filter((pin) => pin.mode !== "unused")
		.map((pin) => ({
			value: pin.id,
			mode: pin.mode,
			capabilities: pin.capabilities,
			label: [pin.label, pin.name, pinModeLabels[pin.mode]]
				.filter(Boolean)
				.join(" · "),
		}));
	const nodes: PulseNodeType[] = snapshot.nodes.map((instance) => {
		const definition = definitionsById.get(instance.typeId);
		if (!definition) throw new Error(`Unknown node type: ${instance.typeId}`);
		const old = existingNodes.get(instance.id);
		const variable = instance.variableId
			? variablesById.get(instance.variableId)
			: undefined;
		return {
			...old,
			id: instance.id,
			type: "pulse",
			position:
				session.pendingPositions.get(instance.id)?.position ??
				(old?.dragging ? old.position : instance.position),
			data: {
				typeId: instance.typeId,
				variableId: instance.variableId,
				hasError: errorNodeIds.has(instance.id),
				title:
					instance.label ??
					(variable
						? `${instance.typeId.includes(".get.") ? "Get" : "Set"} ${variable.name}`
						: definition.title),
				enabled: instance.enabled,
				icon: definition.icon,
				kind: definition.kind,
				pins: resolveNodePins(definition, instance.pinGroups),
				pinGroups: definition.pinGroups,
				pinOptions,
				values: instance.values,
			},
		};
	});
	const nodesById = new Map(nodes.map((node) => [node.id, node]));
	let edges: PulseEdgeType[] = snapshot.edges.map(({ route, ...edge }) => ({
		...existingEdges.get(edge.id),
		...edge,
		data: {
			route,
			pinType: findNodePin(nodesById.get(edge.source), edge.sourceHandle)
				?.dataType,
		},
		type: "pulse",
	}));
	for (const edge of session.pendingConnections.values()) {
		edges = previewConnection(edges, edge, nodes);
	}
	const selected = previous.selectedProjectItem;
	const selectionItems =
		selected?.kind === "folder" ? snapshot.project.folders : snapshot.routines;
	return {
		selectedProjectItem:
			previous.graphId === snapshot.id &&
			selected &&
			selectionItems.some(({ id }) => id === selected.id)
				? selected
				: null,
		variables: snapshot.variables,
		nodeDefinitions: definitions,
		selectedVariableId:
			previous.graphId === snapshot.id &&
			previous.selectedVariableId !== null &&
			variablesById.has(previous.selectedVariableId)
				? previous.selectedVariableId
				: null,
		graphId: snapshot.id,
		activeRoutine: snapshot.activeRoutine,
		routines: snapshot.routines,
		snapshotRevision: previous.snapshotRevision + 1,
		projectPath: snapshot.projectPath,
		project: snapshot.project,
		nodes,
		edges,
		comments: snapshot.comments,
		canUndo: snapshot.canUndo,
		canRedo: snapshot.canRedo,
		dirty: snapshot.dirty,
		diagnostics: snapshot.diagnostics,
		status: "ready",
	};
}
