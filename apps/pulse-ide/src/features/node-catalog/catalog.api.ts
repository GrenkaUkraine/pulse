import { invoke } from "@tauri-apps/api/core";
import type { NodeDefinition } from "../graph-editor/node.types";
import type { VariableStorage } from "../variables/variable.types";

export type DataPinType = "boolean" | "int" | "float" | "string" | "pin";
export type PinType = "execution" | DataPinType;
export type StandardTypes = Record<
	DataPinType,
	{ title: string; color: string; supportedStorage: VariableStorage[] }
>;

interface NodeCatalog {
	definitions: NodeDefinition[];
	dataTypes: StandardTypes;
}

export function getNodeCatalog(): Promise<NodeCatalog> {
	return invoke<NodeCatalog>("get_node_catalog");
}
