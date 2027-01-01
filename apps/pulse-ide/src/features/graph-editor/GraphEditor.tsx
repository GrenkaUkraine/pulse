import { ContextMenu } from "@radix-ui/themes";
import {
	Background,
	BackgroundVariant,
	type Connection,
	type Edge,
	type NodeTypes,
	type OnConnectEnd,
	ReactFlow,
	useNodesInitialized,
	useReactFlow,
	useStoreApi,
	ViewportPortal,
	type XYPosition,
} from "@xyflow/react";
import {
	type DragEvent,
	useCallback,
	useEffect,
	useRef,
	useState,
} from "react";
import { runApplicationCommand } from "../../app/application.commands";
import { cn } from "../../shared/lib/cn";
import PanelContainer from "../../shared/ui/PanelContainer";
import { variableNodeTypeId } from "../variables/variable.types";
import {
	readVariableDrag,
	variableDragType,
	variableDropConnection,
} from "../variables/variable-drag";
import { findNodePin, getConnectionLimits } from "./connection-preview";
import GraphComments, { type CommentPreview } from "./GraphComments";
import GraphControls from "./GraphControls";
import GraphMiniMap from "./GraphMiniMap";
import type { NewNodeConnection } from "./graph.api";
import { useGraphStore } from "./graph.store";
import { focusGraphNodes, type GraphFocusRequest } from "./graph-focus";
import NodeCreationMenu, { type NodeCreationRequest } from "./NodeCreationMenu";
import PulseConnectionLine, {
	PulseConnectionPath,
} from "./PulseConnectionLine";
import PulseEdge from "./PulseEdge";
import PulseNode from "./PulseNode";
import { useWireCutting } from "./useWireCutting";
import WirePoints from "./WirePoints";

const nodeTypes = { pulse: PulseNode } satisfies NodeTypes;
const edgeTypes = { pulse: PulseEdge };
const defaultEdgeOptions = { type: "pulse" };
const nodeCommands = [
	{ id: "cut", label: "Cut" },
	{ id: "copy", label: "Copy" },
	{ id: "duplicate", label: "Duplicate" },
	{ id: "delete", label: "Delete" },
] as const;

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
	const [creation, setCreation] = useState<NodeCreationRequest | null>(null);
	const [context, setContext] = useState<{
		graphId: string;
		edgeId?: string;
		segment?: number;
		pointId?: string;
		commentId?: string;
		position: XYPosition;
	} | null>(null);
	const graphSurface = useRef<HTMLDivElement>(null);
	const { fitView, getNodesBounds, screenToFlowPosition, viewportInitialized } =
		useReactFlow();
	const nodesInitialized = useNodesInitialized();
	const flow = useStoreApi();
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
	const activeCreation =
		creation?.graphId === graphId && status === "ready" ? creation : null;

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

	function onVariableDrop(event: DragEvent) {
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
		setCreation(null);
		graphSurface.current?.focus({ preventScroll: true });
		if (!state.nodes.length) flow.setState({ fitViewQueued: false });
		void mutate({
			type: "createVariableNode",
			variableId: variable.id,
			operation: drag.operation,
			position,
			connection,
		});
	}

	function openContext(
		event: React.MouseEvent,
		target: {
			nodeId?: string;
			edgeId?: string;
			segment?: number;
			pointId?: string;
			commentId?: string;
		},
	) {
		const state = useGraphStore.getState();
		if (!state.graphId || state.status !== "ready" || state.transitioning) {
			event.preventDefault();
			return;
		}
		if (
			target.nodeId &&
			!state.nodes.some((node) => node.id === target.nodeId && node.selected)
		) {
			useGraphStore.setState({
				selectedVariableId: null,
				selectedProjectItem: null,
				nodes: state.nodes.map((node) => ({
					...node,
					selected: node.id === target.nodeId,
				})),
				edges: state.edges.map((edge) => ({ ...edge, selected: false })),
			});
		}
		window.getSelection()?.removeAllRanges();
		setCreation(null);
		setContext({
			graphId: state.activeRoutine ?? state.graphId,
			...target,
			position: screenToFlowPosition({ x: event.clientX, y: event.clientY }),
		});
	}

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
			<ContextMenu.Root key={graphId}>
				<ContextMenu.Trigger>
					<div
						{...handlers}
						ref={graphSurface}
						tabIndex={-1}
						onContextMenuCapture={(event) => {
							if (!(event.target instanceof Element)) return;
							if (event.target.closest("input, textarea, [contenteditable]")) {
								event.stopPropagation();
								return;
							}
							const pointId = event.target
								.closest("[data-wire-point]")
								?.getAttribute("data-wire-point");
							const commentId = event.target
								.closest("[data-graph-comment]")
								?.getAttribute("data-graph-comment");
							if (pointId) {
								openContext(event, { pointId });
							} else if (commentId) {
								openContext(event, { commentId });
							} else if (
								!event.target.closest(
									".react-flow__node, .react-flow__edge, .react-flow__nodesselection-rect",
								)
							) {
								event.preventDefault();
							}
						}}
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
							onDragOver={(event) => {
								if (!event.dataTransfer.types.includes(variableDragType))
									return;
								event.preventDefault();
								event.dataTransfer.dropEffect =
									event.target instanceof Element &&
									(event.target.classList.contains("react-flow__pane") ||
										event.target.closest(".react-flow__handle.connectable"))
										? "copy"
										: "none";
							}}
							onDrop={onVariableDrop}
							onConnect={onConnect}
							onConnectEnd={onConnectEnd}
							onPaneContextMenu={(event) => {
								event.preventDefault();
								openCreation({ x: event.clientX, y: event.clientY });
							}}
							onNodeContextMenu={(event, node) =>
								openContext(event, { nodeId: node.id })
							}
							onEdgeContextMenu={(event, edge) => {
								const segment =
									event.target instanceof Element
										? event.target
												.closest("[data-wire-segment]")
												?.getAttribute("data-wire-segment")
										: undefined;
								openContext(event, {
									edgeId: edge.id,
									segment: Number(segment ?? 0),
								});
							}}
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
								<ViewportPortal>
									<svg
										aria-hidden="true"
										className="pulse-pending-connection pointer-events-none absolute left-0 top-0 overflow-visible"
										width={1}
										height={1}
									>
										<PulseConnectionPath
											from={activeCreation.wire.start}
											to={activeCreation.position}
											fromType={activeCreation.wire.fromType}
											pinType={activeCreation.wire.pinType}
										/>
									</svg>
								</ViewportPortal>
							)}
						</ReactFlow>
					</div>
				</ContextMenu.Trigger>
				{context && context.graphId === graphId && (
					<ContextMenu.Content
						size="1"
						onCloseAutoFocus={(event) => {
							event.preventDefault();
							graphSurface.current?.focus({ preventScroll: true });
						}}
					>
						{context.commentId ? (
							<ContextMenu.Item
								color="red"
								onSelect={() => {
									if (context.commentId)
										void mutate({
											type: "removeComment",
											id: context.commentId,
										});
								}}
							>
								Delete Comment
							</ContextMenu.Item>
						) : context.pointId ? (
							<ContextMenu.Item
								color="red"
								onSelect={() => {
									if (context.pointId)
										void mutate({
											type: "removeWirePoint",
											pointId: context.pointId,
										});
								}}
							>
								Remove Reroute Point
							</ContextMenu.Item>
						) : context.edgeId ? (
							<>
								<ContextMenu.Item
									onSelect={() => {
										if (context.edgeId)
											void mutate({
												type: "addWirePoint",
												edgeId: context.edgeId,
												index: context.segment ?? 0,
												position: context.position,
											});
									}}
								>
									Add Reroute Point
								</ContextMenu.Item>
								<ContextMenu.Item
									color="red"
									onSelect={() => {
										if (context.edgeId)
											void mutate({
												type: "disconnect",
												edgeId: context.edgeId,
											});
									}}
								>
									Disconnect
								</ContextMenu.Item>
							</>
						) : (
							<>
								<ContextMenu.Item
									onSelect={() => addComment(context.position, true)}
								>
									Add Comment
								</ContextMenu.Item>
								<ContextMenu.Separator />
								{nodeCommands.map((command) => (
									<ContextMenu.Item
										key={command.id}
										color={command.id === "delete" ? "red" : undefined}
										onSelect={() => runApplicationCommand(command.id)}
									>
										{command.label}
									</ContextMenu.Item>
								))}
							</>
						)}
					</ContextMenu.Content>
				)}
			</ContextMenu.Root>
			{activeCreation && (
				<NodeCreationMenu
					key={`${activeCreation.client.x}:${activeCreation.client.y}:${activeCreation.from?.nodeId ?? ""}:${activeCreation.from?.portId ?? ""}`}
					request={activeCreation}
					onAddComment={() => addComment(activeCreation.position)}
					onClose={() =>
						setCreation((current) =>
							current === activeCreation ? null : current,
						)
					}
				/>
			)}
		</PanelContainer>
	);
}
