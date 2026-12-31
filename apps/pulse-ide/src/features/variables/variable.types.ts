import type { IntValue } from "../graph-editor/node.types";

export const storageLabels = {
	variable: "Variable",
	constant: "Constant",
	constexpr: "Compile-time constant",
	macro: "Macro",
} as const;

export type VariableStorage = keyof typeof storageLabels;
export type VariableOperation = "get" | "set";

interface VariableBase {
	id: string;
	name: string;
	storage: VariableStorage;
}

export type VariableDefinition = VariableBase &
	(
		| { dataType: "boolean"; initialValue: boolean }
		| { dataType: "int"; initialValue: IntValue }
		| { dataType: "float"; initialValue: number }
		| { dataType: "string"; initialValue: string }
	);

export function variableNodeTypeId(
	dataType: VariableDefinition["dataType"],
	operation: VariableOperation,
) {
	return `variable.${operation}.${dataType}`;
}
