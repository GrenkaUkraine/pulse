import { PlusIcon, XMarkIcon } from "@heroicons/react/16/solid";
import { useGraphStore } from "./graph.store";
import type { NodePinDefinition, PinGroupDefinition } from "./node.types";
import type { PulseNodeData } from "./PulseNode";

export function GroupPinAdd({
	nodeId,
	group,
	data,
}: {
	nodeId: string;
	group: PinGroupDefinition;
	data: PulseNodeData;
}) {
	const mutate = useGraphStore((state) => state.mutate);
	const busy = useGraphStore(
		(state) => state.pending > 0 || state.status !== "ready",
	);
	const count = data.pins.filter((pin) => pin.groupId === group.id).length;
	return (
		<button
			type="button"
			aria-label={`Add input to ${data.title}`}
			disabled={busy || (group.maxCount !== null && count >= group.maxCount)}
			onClick={() =>
				void mutate({ type: "addGroupPin", nodeId, groupId: group.id })
			}
			className="nodrag nopan mx-ui-2 mb-ui-2 flex items-center gap-ui-1 rounded-ui-1 px-ui-1 py-ui-1 text-xs text-ui-muted hover:bg-ui-gray-4 hover:text-ui-foreground disabled:opacity-50"
		>
			<PlusIcon aria-hidden="true" className="size-3.5" />
			Add input
		</button>
	);
}

export function GroupPinRemove({
	nodeId,
	pin,
	data,
}: {
	nodeId: string;
	pin: NodePinDefinition;
	data: PulseNodeData;
}) {
	const mutate = useGraphStore((state) => state.mutate);
	const busy = useGraphStore(
		(state) => state.pending > 0 || state.status !== "ready",
	);
	const group = data.pinGroups.find((group) => group.id === pin.groupId);
	if (
		!group ||
		data.pins.filter((pin) => pin.groupId === group.id).length <= group.minCount
	)
		return null;
	return (
		<button
			type="button"
			aria-label={`Remove ${pin.title ?? pin.id}`}
			title="Remove input"
			disabled={busy}
			onClick={() =>
				void mutate({
					type: "removeGroupPin",
					nodeId,
					groupId: group.id,
					portId: pin.id,
				})
			}
			className="nodrag nopan rounded-ui-1 p-ui-1 text-ui-muted hover:bg-ui-gray-4 hover:text-ui-foreground disabled:opacity-50"
		>
			<XMarkIcon aria-hidden="true" className="size-3" />
		</button>
	);
}
