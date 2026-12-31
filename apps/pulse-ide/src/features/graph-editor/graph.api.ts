import { invoke } from "@tauri-apps/api/core";
import type { GraphDiagnostic } from "../diagnostics/diagnostics.types";
import type { PinMode, ProjectSettings } from "../project/project.types";
import type {
	VariableDefinition,
	VariableOperation,
} from "../variables/variable.types";
import type { NodeDefinition, NodeInstance, PinValue } from "./node.types";

export interface GraphConnection {
	id: string;
	source: string;
	sourceHandle: string;
	target: string;
	targetHandle: string;
}

export interface GraphSnapshot {
	id: string;
	projectPath: string | null;
	project: ProjectSettings;
	variables: VariableDefinition[];
	variableNodeDefinitions: NodeDefinition[];
	nodes: NodeInstance[];
	edges: GraphConnection[];
	canUndo: boolean;
	canRedo: boolean;
	dirty: boolean;
	diagnostics: GraphDiagnostic[];
}

export type GraphFragment = Pick<GraphSnapshot, "nodes" | "edges">;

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
			initialValue?: VariableDefinition["initialValue"];
	  }
	| { type: "deleteVariable"; variableId: string }
	| {
			type: "createVariableNode";
			variableId: string;
			operation: VariableOperation;
			position: NodeInstance["position"];
	  }
	| { type: "setSerialBaudRate"; baudRate: number | null }
	| { type: "setPinName"; pin: string; name: string }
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
			connection?: { nodeId: string; portId: string; newPortId: string };
	  }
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
	| { type: "disconnect"; edgeId: string };

export function getGraph(): Promise<GraphSnapshot> {
	return invoke("get_graph");
}

export function applyGraphAction(action: GraphAction): Promise<GraphSnapshot> {
	return invoke("apply_graph_action", { action });
}
