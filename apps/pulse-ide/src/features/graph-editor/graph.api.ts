import { invoke } from "@tauri-apps/api/core";
import type { Edge, XYPosition } from "@xyflow/react";
import type { GraphDiagnostic } from "../diagnostics/diagnostics.types";
import type { PinType } from "../node-catalog/catalog.api";
import type {
	PinMode,
	ProjectFolder,
	ProjectFolderSection,
	ProjectSettings,
} from "../project/project.types";
import type {
	VariableDefinition,
	VariableOperation,
} from "../variables/variable.types";
import type { NodeDefinition, NodeInstance, PinValue } from "./node.types";

export interface WirePoint {
	id: string;
	position: XYPosition;
}

export type PulseEdgeType = Edge<{ route?: WirePoint[]; pinType?: PinType }>;

export interface GraphConnection {
	id: string;
	source: string;
	sourceHandle: string;
	target: string;
	targetHandle: string;
	route?: WirePoint[];
}

export interface GraphComment {
	id: string;
	title: string;
	position: XYPosition;
	width: number;
	height: number;
}

export type RoutineDataType = VariableDefinition["dataType"];

export interface RoutineParameter {
	id: string;
	name: string;
	dataType: RoutineDataType;
}

export interface RoutineSignature {
	id: string;
	name: string;
	folderId: string | null;
	parameters: RoutineParameter[];
	section: ProjectFolderSection;
	outputs: RoutineParameter[];
	execution: boolean;
	eventProcessing?: { enabled: boolean; payload: RoutineParameter[] };
}

export interface RoutineUsage {
	callNodes: number;
	handlerNodes: number;
	wires: number;
}

export interface GraphSnapshot {
	id: string;
	projectPath: string | null;
	activeRoutine: string | null;
	routines: RoutineSignature[];
	routineNodeDefinitions: NodeDefinition[];
	project: ProjectSettings;
	variables: VariableDefinition[];
	variableNodeDefinitions: NodeDefinition[];
	nodes: NodeInstance[];
	edges: GraphConnection[];
	comments: GraphComment[];
	canUndo: boolean;
	canRedo: boolean;
	dirty: boolean;
	diagnostics: GraphDiagnostic[];
}

export type GraphFragment = Pick<GraphSnapshot, "nodes" | "edges">;

export type NewNodeConnection = {
	nodeId: string;
	portId: string;
	newPortId: string;
};

export type GraphAction =
	| ({ type: "pasteElements" } & GraphFragment)
	| { type: "addGroupPin"; nodeId: string; groupId: string }
	| { type: "removeGroupPin"; nodeId: string; groupId: string; portId: string }
	| { type: "createVariable"; variable: VariableDefinition }
	| {
			type: "updateVariable";
			variableId: string;
			name?: string;
			dataType?: VariableDefinition["dataType"];
			storage?: VariableDefinition["storage"];
			initialValue?: VariableDefinition["initialValue"];
	  }
	| { type: "deleteVariable"; variableId: string }
	| {
			type: "createVariableNode";
			variableId: string;
			operation: VariableOperation;
			position: NodeInstance["position"];
			connection?: NewNodeConnection;
	  }
	| { type: "rebindVariableNode"; nodeId: string; variableId: string }
	| { type: "setSerialBaudRate"; baudRate: number | null }
	| { type: "setPinName"; pin: string; name: string }
	| { type: "updateRoutine"; signature: RoutineSignature }
	| {
			type: "deleteRoutine";
			graphId: string;
			id: string;
			expected: RoutineUsage;
	  }
	| { type: "deleteProjectFolder"; graphId: string; id: string }
	| { type: "addProjectFolder"; folder: ProjectFolder }
	| { type: "renameProjectFolder"; id: string; name: string }
	| { type: "moveProjectFolder"; id: string; parentId: string | null }
	| { type: "setProjectName"; name: string }
	| { type: "setPinMode"; pin: string; mode: PinMode }
	| { type: "setLabel"; nodeId: string; label: string }
	| { type: "setEnabled"; nodeId: string; enabled: boolean }
	| { type: "undo" }
	| { type: "redo" }
	| {
			type: "createNode";
			typeId: string;
			position: NodeInstance["position"];
			connection?: NewNodeConnection;
	  }
	| { type: "addComment"; comment: GraphComment }
	| { type: "renameComment"; id: string; title: string }
	| { type: "moveComment"; id: string; position: XYPosition; nodeIds: string[] }
	| { type: "resizeComment"; id: string; width: number; height: number }
	| { type: "removeComment"; id: string }
	| { type: "moveNodes"; nodes: Pick<NodeInstance, "id" | "position">[] }
	| { type: "setValue"; nodeId: string; portId: string; value: PinValue }
	| { type: "deleteElements"; nodeIds: string[]; edgeIds: string[] }
	| {
			type: "connect";
			source: string;
			sourceHandle: string;
			target: string;
			targetHandle: string;
	  }
	| {
			type: "addWirePoint";
			edgeId: string;
			index: number;
			position: XYPosition;
	  }
	| { type: "moveWirePoint"; pointId: string; position: XYPosition }
	| { type: "removeWirePoint"; pointId: string }
	| {
			type: "branchWire";
			edgeId: string;
			pointId: string;
			target: string;
			targetHandle: string;
	  }
	| { type: "disconnect"; edgeId: string };

export function getGraph(): Promise<GraphSnapshot> {
	return invoke("get_graph");
}

export function applyGraphAction(action: GraphAction): Promise<GraphSnapshot> {
	return invoke("apply_graph_action", { action });
}

export function openRoutineGraph(
	graphId: string,
	id: string | null,
): Promise<GraphSnapshot> {
	return invoke("open_routine", { graphId, id });
}

export function getRoutineUsage(
	graphId: string,
	id: string,
): Promise<RoutineUsage> {
	return invoke("get_routine_usage", { graphId, id });
}
