import { useReactFlow, ViewportPortal, type XYPosition } from "@xyflow/react";
import { type PointerEvent, useEffect, useRef, useState } from "react";
import type { PinType } from "../node-catalog/catalog.api";
import { getPinColor, useCatalogStore } from "../node-catalog/catalog.store";
import { getConnectionLimits } from "./connection-preview";
import type { PulseEdgeType, WirePoint } from "./graph.api";
import { useGraphStore } from "./graph.store";
import { PulseConnectionPath } from "./PulseConnectionLine";

interface WirePointDrag {
	point: WirePoint;
	edge: PulseEdgeType;
	element: HTMLButtonElement;
	pointerId: number;
	start: XYPosition;
	branch: boolean;
	moved: boolean;
}

export default function WirePoints() {
	const dataTypes = useCatalogStore((state) => state.dataTypes);
	const edges = useGraphStore((state) => state.edges);
	const preview = useGraphStore((state) => state.wirePointPreview);
	const { screenToFlowPosition } = useReactFlow();
	const drag = useRef<WirePointDrag | null>(null);
	const [branch, setBranch] = useState<{
		from: XYPosition;
		to: XYPosition;
		pinType?: PinType;
	} | null>(null);
	const points = new Map<string, { point: WirePoint; edge: PulseEdgeType }>();
	for (const edge of edges) {
		for (const point of edge.data?.route ?? []) {
			if (!points.has(point.id)) points.set(point.id, { point, edge });
		}
	}

	useEffect(() => {
		function cancelOnEscape(event: KeyboardEvent) {
			if (event.key !== "Escape" || !drag.current) return;
			event.preventDefault();
			event.stopPropagation();
			const { element, pointerId } = drag.current;
			drag.current = null;
			if (element.hasPointerCapture(pointerId))
				element.releasePointerCapture(pointerId);
			setBranch(null);
			useGraphStore.setState({ wirePointPreview: null });
		}
		window.addEventListener("keydown", cancelOnEscape, true);
		return () => {
			window.removeEventListener("keydown", cancelOnEscape, true);
			if (drag.current) useGraphStore.setState({ wirePointPreview: null });
		};
	}, []);

	function startDrag(
		event: PointerEvent<HTMLButtonElement>,
		point: WirePoint,
		edge: PulseEdgeType,
	) {
		const state = useGraphStore.getState();
		if (
			event.button !== 0 ||
			drag.current ||
			state.status !== "ready" ||
			state.transitioning
		)
			return;
		event.preventDefault();
		event.stopPropagation();
		const element = event.currentTarget;
		const start = screenToFlowPosition({ x: event.clientX, y: event.clientY });
		element.setPointerCapture(event.pointerId);
		drag.current = {
			point,
			edge,
			element,
			pointerId: event.pointerId,
			start,
			branch: event.shiftKey,
			moved: false,
		};
	}

	function move(event: PointerEvent<HTMLButtonElement>) {
		const current = drag.current;
		if (current?.pointerId !== event.pointerId) return;
		const to = screenToFlowPosition({ x: event.clientX, y: event.clientY });
		current.moved = true;
		if (current.branch) {
			setBranch({
				from: current.point.position,
				to,
				pinType: current.edge.data?.pinType,
			});
		} else {
			useGraphStore.setState({
				wirePointPreview: {
					id: current.point.id,
					position: movedPosition(current, to),
				},
			});
		}
	}

	function finish(event: PointerEvent<HTMLButtonElement>, cancelled = false) {
		const current = drag.current;
		if (current?.pointerId !== event.pointerId) return;
		event.stopPropagation();
		drag.current = null;
		setBranch(null);
		if (cancelled || !current.moved) {
			useGraphStore.setState({ wirePointPreview: null });
			return;
		}
		const state = useGraphStore.getState();
		if (current.branch) {
			const input = document
				.elementFromPoint(event.clientX, event.clientY)
				?.closest<HTMLElement>(".react-flow__handle.target.connectable");
			const target = input?.dataset.nodeid;
			const targetHandle = input?.dataset.handleid;
			if (!target || !targetHandle) return;
			const { edge, point } = current;
			const limits = getConnectionLimits(
				{ ...edge, target, targetHandle },
				state.nodes,
			);
			if (!limits) return;
			const outgoing = state.edges.filter(
				(other) =>
					other.source === edge.source &&
					other.sourceHandle === edge.sourceHandle,
			);
			const incoming = state.edges.filter(
				(other) =>
					other.target === target && other.targetHandle === targetHandle,
			);
			if (
				outgoing.length >= limits.sourceLimit ||
				incoming.length >= limits.targetLimit ||
				incoming.some(
					(other) =>
						other.source === edge.source &&
						other.sourceHandle === edge.sourceHandle,
				)
			)
				return;
			void state.mutate({
				type: "branchWire",
				edgeId: edge.id,
				pointId: point.id,
				target,
				targetHandle,
			});
			return;
		}
		const to = screenToFlowPosition({ x: event.clientX, y: event.clientY });
		const position = movedPosition(current, to);
		const pending = { id: current.point.id, position };
		useGraphStore.setState({ wirePointPreview: pending });
		void state
			.mutate({ type: "moveWirePoint", pointId: current.point.id, position })
			.finally(() => {
				if (useGraphStore.getState().wirePointPreview === pending)
					useGraphStore.setState({ wirePointPreview: null });
			});
	}

	return (
		<ViewportPortal>
			{branch && (
				<svg
					aria-hidden="true"
					className="pointer-events-none absolute left-0 top-0 overflow-visible"
					width={1}
					height={1}
				>
					<PulseConnectionPath
						from={branch.from}
						to={branch.to}
						fromType="source"
						pinType={branch.pinType}
					/>
				</svg>
			)}
			{Array.from(points.values(), ({ point, edge }) => {
				const { x, y } =
					point.id === preview?.id ? preview.position : point.position;
				return (
					<button
						key={point.id}
						type="button"
						data-wire-point={point.id}
						title="Drag to move · Shift+drag to branch"
						aria-label="Reroute point"
						className="nodrag nopan nokey touch-none pointer-events-auto absolute size-3 -translate-1/2 cursor-grab rounded-full active:cursor-grabbing"
						style={{
							left: x,
							top: y,
							backgroundColor: getPinColor(dataTypes, edge.data?.pinType),
						}}
						onPointerDown={(event) => startDrag(event, point, edge)}
						onPointerMove={move}
						onPointerUp={(event) => finish(event)}
						onPointerCancel={(event) => finish(event, true)}
						onLostPointerCapture={(event) => finish(event, true)}
						onClick={(event) => event.stopPropagation()}
					/>
				);
			})}
		</ViewportPortal>
	);
}

function movedPosition(
	{ point, start }: WirePointDrag,
	to: XYPosition,
): XYPosition {
	return {
		x: point.position.x + to.x - start.x,
		y: point.position.y + to.y - start.y,
	};
}
