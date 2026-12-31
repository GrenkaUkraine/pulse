import type {
	ConnectionLineComponentProps,
	HandleType,
	XYPosition,
} from "@xyflow/react";
import { getPulseEdgePath } from "./PulseEdge";

export default function PulseConnectionLine({
	fromX,
	fromY,
	toX,
	toY,
	fromHandle,
}: ConnectionLineComponentProps) {
	return (
		<PulseConnectionPath
			from={{ x: fromX, y: fromY }}
			to={{ x: toX, y: toY }}
			fromType={fromHandle.type}
		/>
	);
}

export function PulseConnectionPath({
	from,
	to,
	fromType,
}: {
	from: XYPosition;
	to: XYPosition;
	fromType: HandleType;
}) {
	const [source, target] = fromType === "source" ? [from, to] : [to, from];
	const path = getPulseEdgePath(source.x, source.y, target.x, target.y);
	return <path d={path} fill="none" stroke="white" strokeWidth={1.5} />;
}
