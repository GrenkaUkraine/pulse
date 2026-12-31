import { BaseEdge, type EdgeProps } from "@xyflow/react";
import { usePinColor } from "../node-catalog/catalog.store";
import type { PulseEdgeType } from "./graph.api";
import { useGraphStore } from "./graph.store";

export default function PulseEdge({
	sourceX,
	sourceY,
	targetX,
	targetY,
	style,
	id,
	interactionWidth,
	data,
}: EdgeProps<PulseEdgeType>) {
	const color = usePinColor(data?.pinType);
	const preview = useGraphStore((state) =>
		data?.route?.some((point) => point.id === state.wirePointPreview?.id)
			? state.wirePointPreview
			: null,
	);
	const points = [
		{ id: "source", position: { x: sourceX, y: sourceY } },
		...(data?.route?.map((point) =>
			point.id === preview?.id ? preview : point,
		) ?? []),
		{ id: "target", position: { x: targetX, y: targetY } },
	];

	return points.slice(1).map(({ id: pointId, position }, index) => {
		const from = points[index].position;
		return (
			<g key={pointId} data-wire-segment={index}>
				<BaseEdge
					id={index === 0 ? id : undefined}
					path={getPulseEdgePath(from.x, from.y, position.x, position.y)}
					interactionWidth={interactionWidth}
					style={{
						...style,
						stroke: `var(--pulse-edge-stroke, ${color})`,
						strokeWidth: 1.5,
					}}
				/>
			</g>
		);
	});
}

export function getPulseEdgePath(
	sourceX: number,
	sourceY: number,
	targetX: number,
	targetY: number,
): string {
	const distanceX = targetX - sourceX;
	const distanceY = targetY - sourceY;
	const isForward = distanceX > 0;
	const lead = isForward ? Math.min(16, distanceX / 4) : 8;
	const startX = sourceX + lead;
	const endX = targetX - lead;
	const bend = isForward
		? Math.min(100, (endX - startX) / 2)
		: Math.min(100, 20 + Math.hypot(distanceX, distanceY) / 4);
	return [
		`M ${sourceX} ${sourceY}`,
		`L ${startX} ${sourceY}`,
		`C ${startX + bend} ${sourceY}, ${endX - bend} ${targetY}, ${endX} ${targetY}`,
		`L ${targetX} ${targetY}`,
	].join(" ");
}
