import { variableNodeKey } from "../node-catalog/catalog.store";
import {
	type VariableDefinition,
	type VariableOperation,
	variableNodeTypeId,
} from "../variables/variable.types";
import { canConnectPins } from "./connection-preview";
import type { NodeDefinition, NodePinDefinition } from "./node.types";
import { resolveNodePins } from "./pin-groups";

interface Candidate {
	key: string;
	node: NodeDefinition;
	title: string;
	variable?: { variableId: string; operation: VariableOperation };
}

export interface Choice extends Candidate {
	pin?: NodePinDefinition;
	showPort: boolean;
}

export function searchNodeChoices(
	definitions: NodeDefinition[],
	graphDefinitions: NodeDefinition[],
	variables: VariableDefinition[],
	search: string,
	connecting: boolean,
	origin?: NodePinDefinition,
): Choice[] {
	const candidates: Candidate[] = definitions.map((node) => ({
		key: node.id,
		node,
		title: node.title,
	}));
	const byId = new Map(graphDefinitions.map((node) => [node.id, node]));
	for (const variable of variables) {
		for (const operation of ["get", "set"] as const) {
			if (operation === "set" && variable.storage !== "variable") continue;
			const node = byId.get(variableNodeTypeId(variable.dataType, operation));
			if (!node) continue;
			candidates.push({
				key: variableNodeKey(variable.id, operation),
				node,
				title: `${operation === "get" ? "Get" : "Set"} ${variable.name}`,
				variable: { variableId: variable.id, operation },
			});
		}
	}

	const words = search.split(/\s+/);
	return candidates.flatMap((candidate) => {
		const { node, title } = candidate;
		const description = [
			title,
			node.category.title,
			node.description,
			node.id,
		].join(" ");
		const pins: (NodePinDefinition | undefined)[] = connecting
			? origin
				? resolveNodePins(node, {}).filter((pin) =>
						origin.direction === "output"
							? canConnectPins(origin, pin)
							: canConnectPins(pin, origin),
					)
				: []
			: [undefined];
		return pins
			.filter((pin) => {
				const text =
					`${description} ${pin?.title ?? pin?.id ?? ""}`.toLowerCase();
				return words.every((word) => text.includes(word));
			})
			.map((pin) => ({ ...candidate, pin, showPort: pins.length > 1 }));
	});
}

export function groupChoices(choices: Choice[]) {
	const categories = new Map<
		string,
		{ id: string; title: string; choices: Choice[] }
	>();
	for (const choice of choices) {
		const { id, title } = choice.node.category;
		let category = categories.get(id);
		if (!category) {
			category = { id, title, choices: [] };
			categories.set(id, category);
		}
		category.choices.push(choice);
	}
	return [...categories.values()];
}
