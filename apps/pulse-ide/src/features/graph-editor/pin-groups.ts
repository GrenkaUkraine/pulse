import type {
	InstancePin,
	NodeDefinition,
	NodePinDefinition,
} from "./node.types";

export function resolveNodePins(
	definition: NodeDefinition,
	groups: Record<string, InstancePin[]>,
): NodePinDefinition[] {
	return [
		...definition.pins,
		...definition.pinGroups.flatMap((group) => {
			const pins =
				groups[group.id] ??
				Array.from({ length: group.initialCount }, (_, index) => ({
					id: group.initialIds[index] ?? `${group.id}_${index + 1}`,
				}));
			return pins.map(
				(pin, index): NodePinDefinition => ({
					id: pin.id,
					title:
						(pin.title ??
							group.titleTemplate.replace("{index}", String(index + 1))) ||
						undefined,
					groupId: group.id,
					direction: group.direction,
					dataType: group.dataType,
					defaultValue: group.defaultValue,
					control: "integer",
					showControl: group.showControl,
					maxConnections: 1,
				}),
			);
		}),
	];
}
