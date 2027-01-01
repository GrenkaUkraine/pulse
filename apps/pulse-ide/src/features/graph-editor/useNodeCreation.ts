import {
	type OnConnectEnd,
	useReactFlow,
	type XYPosition,
} from "@xyflow/react";
import { type MouseEvent as ReactMouseEvent, useState } from "react";
import { findNodePin } from "./connection-preview";
import { useGraphStore } from "./graph.store";
import type { NodeCreationRequest } from "./NodeCreationMenu";

export function useNodeCreation(graphId: string | null, ready: boolean) {
	const { screenToFlowPosition } = useReactFlow();
	const nodes = useGraphStore((state) => state.nodes);
	const [creation, setCreation] = useState<NodeCreationRequest | null>(null);
	const activeCreation =
		creation?.graphId === graphId && ready ? creation : null;

	function openCreation(
		client: XYPosition,
		from?: NodeCreationRequest["from"],
		wire?: NodeCreationRequest["wire"],
	) {
		const state = useGraphStore.getState();
		if (!state.graphId || state.status !== "ready" || state.transitioning)
			return;
		setCreation({
			graphId: state.activeRoutine ?? state.graphId,
			client,
			position: screenToFlowPosition(client),
			from,
			wire,
		});
	}

	function onPaneContextMenu(event: MouseEvent | ReactMouseEvent) {
		event.preventDefault();
		openCreation({ x: event.clientX, y: event.clientY });
	}

	const onConnectEnd: OnConnectEnd = (event, connection) => {
		if (
			connection.isValid ||
			connection.toHandle ||
			!connection.fromHandle?.id ||
			!connection.from
		)
			return;
		const pointer = "changedTouches" in event ? event.changedTouches[0] : event;
		if (!pointer || event.type === "touchcancel") return;
		const { clientX, clientY } = pointer;
		if (
			!document
				.elementFromPoint(clientX, clientY)
				?.classList.contains("react-flow__pane")
		)
			return;
		const pin = findNodePin(
			nodes.find((node) => node.id === connection.fromHandle?.nodeId),
			connection.fromHandle.id,
		);
		openCreation(
			{ x: clientX, y: clientY },
			{
				nodeId: connection.fromHandle.nodeId,
				portId: connection.fromHandle.id,
			},
			{
				start: connection.from,
				fromType: connection.fromHandle.type,
				pinType: pin?.dataType,
			},
		);
	};

	function closeCreation() {
		setCreation((current) => (current === activeCreation ? null : current));
	}

	function dismissCreation() {
		setCreation(null);
	}

	return {
		activeCreation,
		closeCreation,
		dismissCreation,
		onConnectEnd,
		onPaneContextMenu,
	};
}
