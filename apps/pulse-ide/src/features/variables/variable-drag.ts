import { canConnectPins } from "../graph-editor/connection-preview";
import type {
	NodeDefinition,
	NodePinDefinition,
} from "../graph-editor/node.types";
import type { VariableOperation } from "./variable.types";

export const variableDragType = "application/x-pulse-variable";

export function variableDragData(
	graphId: string,
	variableId: string,
	operation: VariableOperation,
) {
	return `${graphId}:${variableId}:${operation}`;
}

export function readVariableDrag(data: string):
	| {
			graphId: string;
			variableId: string;
			operation: VariableOperation;
	  }
	| undefined {
	const [graphId, variableId, operation, extra] = data.split(":");
	if (
		!graphId ||
		!variableId ||
		extra !== undefined ||
		(operation !== "get" && operation !== "set")
	)
		return;
	return { graphId, variableId, operation };
}

export function variableDropConnection(
	node: NodeDefinition,
	pin: NodePinDefinition,
) {
	return node.pins.find((candidate) =>
		pin.direction === "input"
			? canConnectPins(candidate, pin)
			: canConnectPins(pin, candidate),
	)?.id;
}
