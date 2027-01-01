import { useReactFlow, useStoreApi } from "@xyflow/react";
import type { DragEvent } from "react";
import { variableNodeTypeId } from "../variables/variable.types";
import {
	readVariableDrag,
	variableDragType,
	variableDropConnection,
} from "../variables/variable-drag";
import { findNodePin } from "./connection-preview";
import type { NewNodeConnection } from "./graph.api";
import { useGraphStore } from "./graph.store";

export function useVariableDrop(onAccepted: () => void) {
	const { screenToFlowPosition } = useReactFlow();
	const flow = useStoreApi();

	function onDragOver(event: DragEvent) {
		if (!event.dataTransfer.types.includes(variableDragType)) return;
		event.preventDefault();
		event.dataTransfer.dropEffect =
			event.target instanceof Element &&
			(event.target.classList.contains("react-flow__pane") ||
				event.target.closest(".react-flow__handle.connectable"))
				? "copy"
				: "none";
	}

	function onDrop(event: DragEvent) {
		if (!event.dataTransfer.types.includes(variableDragType)) return;
		event.preventDefault();
		const drag = readVariableDrag(event.dataTransfer.getData(variableDragType));
		const state = useGraphStore.getState();
		if (
			!drag ||
			drag.graphId !== state.graphId ||
			state.status !== "ready" ||
			state.openingProject ||
			state.transitioning
		)
			return;
		const variable = state.variables.find(({ id }) => id === drag.variableId);
		if (
			!variable ||
			(drag.operation === "set" && variable.storage !== "variable")
		)
			return;
		const target = event.target;
		if (!(target instanceof Element)) return;
		const position = screenToFlowPosition({
			x: event.clientX,
			y: event.clientY,
		});
		let connection: NewNodeConnection | undefined;
		const handle = target.closest<HTMLElement>(
			".react-flow__handle.connectable",
		);
		if (handle) {
			const { nodeid, handleid } = handle.dataset;
			if (!nodeid || !handleid) return;
			const pin = findNodePin(
				state.nodes.find(({ id }) => id === nodeid),
				handleid,
			);
			const typeId = variableNodeTypeId(variable.dataType, drag.operation);
			const definition = state.nodeDefinitions.find(({ id }) => id === typeId);
			const newPortId =
				pin && definition && variableDropConnection(definition, pin);
			if (!newPortId || !pin) return;
			connection = { nodeId: nodeid, portId: handleid, newPortId };
			position.x += pin.direction === "input" ? -220 : 22;
			position.y -= 30;
		} else if (!target.classList.contains("react-flow__pane")) {
			return;
		}
		onAccepted();
		if (!state.nodes.length) flow.setState({ fitViewQueued: false });
		void state.mutate({
			type: "createVariableNode",
			variableId: variable.id,
			operation: drag.operation,
			position,
			connection,
		});
	}

	return { onDragOver, onDrop };
}
