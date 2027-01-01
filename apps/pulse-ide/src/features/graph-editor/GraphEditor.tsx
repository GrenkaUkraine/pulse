import {
	Background,
	BackgroundVariant,
	type Connection,
	type Edge,
	type NodeTypes,
	ReactFlow,
	useNodesInitialized,
	useReactFlow,
	type XYPosition,
} from "@xyflow/react";
import { useCallback, useEffect, useRef, useState } from "react";
import { cn } from "../../shared/lib/cn";
import PanelContainer from "../../shared/ui/PanelContainer";
import { getConnectionLimits } from "./connection-preview";
import GraphComments, { type CommentPreview } from "./GraphComments";
import GraphContextMenu, { useGraphContextMenu } from "./GraphContextMenu";
import GraphControls from "./GraphControls";
import GraphMiniMap from "./GraphMiniMap";
import { useGraphStore } from "./graph.store";
import { focusGraphNodes, type GraphFocusRequest } from "./graph-focus";
import NodeCreationMenu from "./NodeCreationMenu";
import PulseConnectionLine, { PendingConnection } from "./PulseConnectionLine";
import PulseEdge from "./PulseEdge";
import PulseNode from "./PulseNode";
import { useNodeCreation } from "./useNodeCreation";
import { useVariableDrop } from "./useVariableDrop";
import { useWireCutting } from "./useWireCutting";
import WirePoints from "./WirePoints";

const nodeTypes = { pulse: PulseNode } satisfies NodeTypes;
const edgeTypes = { pulse: PulseEdge };
const defaultEdgeOptions = { type: "pulse" };
export default function GraphEditor({
	focusRequest,
	onFocusHandled,
}: {
	focusRequest: GraphFocusRequest | null;
	onFocusHandled: (request: GraphFocusRequest) => void;
}) {
	const [miniMapOpen, setMiniMapOpen] = useState(true);
	const [commentPreview, setCommentPreview] = useState<CommentPreview | null>(
		null,
	);
	const graphSurface = useRef<HTMLDivElement>(null);
	const { fitView, getNodesBounds, viewportInitialized } = useReactFlow();
	const nodesInitialized = useNodesInitialized();
	const { cutting, handlers } = useWireCutting();
	const graphId = useGraphStore(
		(state) => state.activeRoutine ?? state.graphId,
	);
	const nodes = useGraphStore((state) => state.nodes);
	const visibleNodes =
		commentPreview?.type === "move"
			? nodes.map((node) => {
					const position = commentPreview.nodes.get(node.id);
					return position ? { ...node, position } : node;
				})
			: nodes;
	const edges = useGraphStore((state) => state.edges);
	const onNodesChange = useGraphStore((state) => state.onNodesChange);
	const onEdgesChange = useGraphStore((state) => state.onEdgesChange);
	const loadGraph = useGraphStore((state) => state.loadGraph);
	const mutate = useGraphStore((state) => state.mutate);
	const status = useGraphStore((state) => state.status);
	const {
		activeCreation,
		closeCreation,
		dismissCreation,
		onConnectEnd,
		onPaneContextMenu,
	} = useNodeCreation(graphId, status === "ready");
	const { context, openContext, onContextMenuCapture, onEdgeContextMenu } =
		useGraphContextMenu(dismissCreation);

	const { onDragOver, onDrop } = useVariableDrop(() => {
		dismissCreation();
		graphSurface.current?.focus({ preventScroll: true });
	});

	useEffect(() => {
		void loadGraph();
	}, [loadGraph]);

	useEffect(() => {
		if (!focusRequest || status !== "ready") return;
		if (focusRequest.graphId !== graphId || !nodes.length) {
			onFocusHandled(focusRequest);
			return;
		}
		if (!nodesInitialized || !viewportInitialized) return;
		const frame = requestAnimationFrame(() => {
			const current = useGraphStore.getState();
			if (
				(current.activeRoutine ?? current.graphId) !== focusRequest.graphId ||
				current.status !== "ready" ||
				current.openingProject ||
				current.transitioning
			) {
				onFocusHandled(focusRequest);
				return;
			}
			if (!focusGraphNodes(focusRequest.nodeIds, fitView)) {
				void fitView({ padding: 0.2, duration: 200 });
			}
			onFocusHandled(focusRequest);
		});
		return () => cancelAnimationFrame(frame);
	}, [
		fitView,
		focusRequest,
		graphId,
		nodes.length,
		nodesInitialized,
		onFocusHandled,
		status,
		viewportInitialized,
	]);

	const canConnect = useCallback(
		(connection: Connection | Edge) =>
			getConnectionLimits(connection, nodes) !== undefined,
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

	function addComment(position: XYPosition, includeSelection = false) {
		const selected = includeSelection
			? useGraphStore.getState().nodes.filter((node) => node.selected)
			: [];
		const bounds = selected.length
			? getNodesBounds(selected.map(({ id }) => id))
			: null;
		void mutate({
			type: "addComment",
			comment: {
				id: crypto.randomUUID(),
				title: "Comment",
				position: bounds ? { x: bounds.x - 20, y: bounds.y - 42 } : position,
				width: bounds ? Math.max(bounds.width + 40, 180) : 260,
				height: bounds ? bounds.height + 62 : 150,
			},
		});
	}

	return (
		<PanelContainer
			hasPadding={false}
			hasGap={false}
			className="select-none overflow-hidden"
		>
			<GraphContextMenu
				graphId={graphId}
				context={context}
				onAddComment={(position) => addComment(position, true)}
				onRestoreFocus={() =>
					graphSurface.current?.focus({ preventScroll: true })
				}
			>
				<div
					{...handlers}
					ref={graphSurface}
					tabIndex={-1}
					onContextMenuCapture={onContextMenuCapture}
					onPointerDownCapture={(event) => {
						handlers.onPointerDownCapture(event);
						if (
							!event.defaultPrevented &&
							event.button === 0 &&
							event.target instanceof Element &&
							event.target.closest(
								".react-flow__pane, .react-flow__node, .react-flow__edge, [data-wire-point]",
							) &&
							!event.target.closest(
								"input, textarea, select, button:not([data-wire-point]), [contenteditable]",
							)
						) {
							graphSurface.current?.focus({ preventScroll: true });
							window.getSelection()?.removeAllRanges();
						}
					}}
					className={
						cutting
							? "h-full outline-none pulse-wire-cutting"
							: "h-full outline-none"
					}
				>
					<ReactFlow
						key={graphId}
						className={cn(
							"pulse-graph",
							navigator.userAgent.includes("Linux") && "pulse-graph-linux",
						)}
						proOptions={{ hideAttribution: true }}
						nodes={visibleNodes}
						nodeTypes={nodeTypes}
						edges={edges}
						edgeTypes={edgeTypes}
						defaultEdgeOptions={defaultEdgeOptions}
						connectionLineComponent={PulseConnectionLine}
						onDragOver={onDragOver}
						onDrop={onDrop}
						onConnect={onConnect}
						onConnectEnd={onConnectEnd}
						onPaneContextMenu={onPaneContextMenu}
						onNodeContextMenu={(event, node) =>
							openContext(event, { nodeId: node.id })
						}
						onEdgeContextMenu={onEdgeContextMenu}
						onSelectionContextMenu={(event) => openContext(event, {})}
						isValidConnection={canConnect}
						onNodesChange={onNodesChange}
						onEdgesChange={onEdgesChange}
						onPaneClick={() => useGraphStore.getState().selectVariable(null)}
						onSelectionStart={() => window.getSelection()?.removeAllRanges()}
						deleteKeyCode={null}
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
						<WirePoints />
						<GraphComments
							preview={commentPreview}
							onPreview={setCommentPreview}
						/>
						{activeCreation?.wire && (
							<PendingConnection
								from={activeCreation.wire.start}
								to={activeCreation.position}
								fromType={activeCreation.wire.fromType}
								pinType={activeCreation.wire.pinType}
							/>
						)}
					</ReactFlow>
				</div>
			</GraphContextMenu>
			{activeCreation && (
				<NodeCreationMenu
					key={`${activeCreation.client.x}:${activeCreation.client.y}:${activeCreation.from?.nodeId ?? ""}:${activeCreation.from?.portId ?? ""}`}
					request={activeCreation}
					onAddComment={() => addComment(activeCreation.position)}
					onClose={closeCreation}
				/>
			)}
		</PanelContainer>
	);
}
