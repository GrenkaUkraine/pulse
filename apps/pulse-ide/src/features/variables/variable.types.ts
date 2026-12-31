import type { IntValue } from "../graph-editor/node.types";

export type VariableOperation = "get" | "set";

interface VariableBase {
	id: string;
	name: string;
}

export type VariableDefinition = VariableBase &
	(
		| { dataType: "boolean"; initialValue: boolean }
		| { dataType: "int"; initialValue: IntValue }
		| { dataType: "float"; initialValue: number }
		| { dataType: "string"; initialValue: string }
	);
