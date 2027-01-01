import {
	type ConnectionLineComponentProps,
	type HandleType,
	ViewportPortal,
	type XYPosition,
} from "@xyflow/react";
import type { PinType } from "../node-catalog/catalog.api";
import { usePinColor } from "../node-catalog/catalog.store";
import { findNodePin } from "./connection-preview";
import { useGraphStore } from "./graph.store";
import { getPulseEdgePath } from "./PulseEdge";

export default function PulseConnectionLine({
	fromX,
	fromY,
	toX,
	toY,
	fromHandle,
}: ConnectionLineComponentProps) {
	const pinType = useGraphStore(
		(state) =>
			findNodePin(
				state.nodes.find((node) => node.id === fromHandle.nodeId),
				fromHandle.id,
			)?.dataType,
	);
	return (
		<PulseConnectionPath
			from={{ x: fromX, y: fromY }}
			to={{ x: toX, y: toY }}
			fromType={fromHandle.type}
			pinType={pinType}
		/>
	);
}

interface ConnectionPathProps {
	from: XYPosition;
	to: XYPosition;
	fromType: HandleType;
	pinType?: PinType;
}

export function PendingConnection(props: ConnectionPathProps) {
	return (
		<ViewportPortal>
			<svg
				aria-hidden="true"
				className="pulse-pending-connection pointer-events-none absolute left-0 top-0 overflow-visible"
				width={1}
				height={1}
			>
				<PulseConnectionPath {...props} />
			</svg>
		</ViewportPortal>
	);
}

export function PulseConnectionPath({
	from,
	to,
	fromType,
	pinType,
}: ConnectionPathProps) {
	const color = usePinColor(pinType);
	const [source, target] = fromType === "source" ? [from, to] : [to, from];
	const path = getPulseEdgePath(source.x, source.y, target.x, target.y);
	return <path d={path} fill="none" stroke={color} strokeWidth={1.5} />;
}
