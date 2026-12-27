import {
	Background,
	BackgroundVariant,
	type Connection,
	type Edge,
	type NodeTypes,
	ReactFlow,
} from "@xyflow/react";
import { useCallback, useEffect, useState } from "react";
import PanelContainer from "../../shared/ui/PanelContainer";
import { getPinLimit } from "./connection-preview";
import GraphControls from "./GraphControls";
import GraphMiniMap from "./GraphMiniMap";
import { useGraphStore } from "./graph.store";
import PulseConnectionLine from "./PulseConnectionLine";
import PulseEdge from "./PulseEdge";
import PulseNode from "./PulseNode";
import { useWireCutting } from "./useWireCutting";

const nodeTypes = { pulse: PulseNode } satisfies NodeTypes;
const edgeTypes = { pulse: PulseEdge };
const defaultEdgeOptions = { type: "pulse" };

export default function GraphEditor() {
	const [miniMapOpen, setMiniMapOpen] = useState(true);
	const { cutting, handlers } = useWireCutting();
	const graphId = useGraphStore((state) => state.graphId);
	const nodes = useGraphStore((state) => state.nodes);
	const edges = useGraphStore((state) => state.edges);
	const onNodesChange = useGraphStore((state) => state.onNodesChange);
	const onEdgesChange = useGraphStore((state) => state.onEdgesChange);
	const loadGraph = useGraphStore((state) => state.loadGraph);
	const mutate = useGraphStore((state) => state.mutate);
	const status = useGraphStore((state) => state.status);

	useEffect(() => {
		void loadGraph();
	}, [loadGraph]);

	useEffect(() => {
		function onKeyDown(event: KeyboardEvent) {
			if (
				event.defaultPrevented ||
				event.repeat ||
				event.altKey ||
				(!event.ctrlKey && !event.metaKey)
			)
				return;
			if (
				event.target instanceof Element &&
				event.target.closest(
					"input, textarea, select, [contenteditable]:not([contenteditable='false'])",
				)
			)
				return;
			const redo =
				(event.code === "KeyZ" && event.shiftKey) ||
				(event.code === "KeyY" && !event.shiftKey);
			if (event.code !== "KeyZ" && !redo) return;
			const state = useGraphStore.getState();
			if (
				state.status !== "ready" ||
				state.pending > 0 ||
				state.nodes.some((node) => node.dragging)
			)
				return;
			event.preventDefault();
			if (redo ? state.canRedo : state.canUndo) {
				void state.mutate({ type: redo ? "redo" : "undo" });
			}
		}
		window.addEventListener("keydown", onKeyDown, true);
		return () => window.removeEventListener("keydown", onKeyDown, true);
	}, []);

	const canConnect = useCallback(
		(connection: Connection | Edge) => {
			if (connection.source === connection.target) return false;
			const source = nodes
				.find((node) => node.id === connection.source)
				?.data.pins.find((pin) => pin.id === connection.sourceHandle);
			const target = nodes
				.find((node) => node.id === connection.target)
				?.data.pins.find((pin) => pin.id === connection.targetHandle);
			return (
				source?.direction === "output" &&
				target?.direction === "input" &&
				source.dataType === target.dataType &&
				getPinLimit(source) > 0 &&
				getPinLimit(target) > 0
			);
		},
		[nodes],
	);

	const onConnect = useCallback(
		(connection: Connection) => {
			if (!connection.sourceHandle || !connection.targetHandle) return;
			void mutate({
				type: "connect",
				source: connection.source,
				sourceHandle: connection.sourceHandle,
				target: connection.target,
				targetHandle: connection.targetHandle,
			});
		},
		[mutate],
	);

	return (
		<PanelContainer
			hasPadding={false}
			hasGap={false}
			className="overflow-hidden"
		>
			<div
				{...handlers}
				className={cutting ? "h-full pulse-wire-cutting" : "h-full"}
			>
				<ReactFlow
					key={graphId}
					className="pulse-graph"
					proOptions={{ hideAttribution: true }}
					nodes={nodes}
					nodeTypes={nodeTypes}
					edges={edges}
					edgeTypes={edgeTypes}
					defaultEdgeOptions={defaultEdgeOptions}
					connectionLineComponent={PulseConnectionLine}
					onConnect={onConnect}
					isValidConnection={canConnect}
					onNodesChange={onNodesChange}
					onEdgesChange={onEdgesChange}
					deleteKeyCode={["Backspace", "Delete"]}
					onEdgeDoubleClick={(event, edge) => {
						event.preventDefault();
						void mutate({ type: "disconnect", edgeId: edge.id });
					}}
					onBeforeDelete={async ({ nodes, edges }) => {
						await mutate({
							type: "deleteElements",
							nodeIds: nodes.map((node) => node.id),
							edgeIds: edges.map((edge) => edge.id),
						});
						return false;
					}}
					nodesDraggable={status === "ready"}
					nodesConnectable={status === "ready"}
					colorMode="dark"
					fitView
				>
					<Background
						variant={BackgroundVariant.Dots}
						color="var(--gray-6)"
						gap={20}
						size={1}
					/>
					<GraphMiniMap
						open={miniMapOpen}
						onToggle={() => setMiniMapOpen((open) => !open)}
					/>
					<GraphControls />
				</ReactFlow>
			</div>
		</PanelContainer>
	);
}
