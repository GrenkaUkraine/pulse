import { ContextMenu } from "@radix-ui/themes";
import { type Edge, useReactFlow, type XYPosition } from "@xyflow/react";
import { type MouseEvent, type ReactNode, useState } from "react";
import { runApplicationCommand } from "../../app/application.commands";
import { useGraphStore } from "./graph.store";

const nodeCommands = [
	{ id: "cut", label: "Cut" },
	{ id: "copy", label: "Copy" },
	{ id: "duplicate", label: "Duplicate" },
	{ id: "delete", label: "Delete" },
] as const;

interface ContextTarget {
	nodeId?: string;
	edgeId?: string;
	segment?: number;
	pointId?: string;
	commentId?: string;
}

interface GraphMenuContext extends ContextTarget {
	graphId: string;
	position: XYPosition;
}

export function useGraphContextMenu(onOpen: () => void) {
	const { screenToFlowPosition } = useReactFlow();
	const [context, setContext] = useState<GraphMenuContext | null>(null);

	function openContext(event: MouseEvent, target: ContextTarget) {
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
		onOpen();
		setContext({
			graphId: state.activeRoutine ?? state.graphId,
			...target,
			position: screenToFlowPosition({ x: event.clientX, y: event.clientY }),
		});
	}

	function onContextMenuCapture(event: MouseEvent) {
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
	}
	function onEdgeContextMenu(event: MouseEvent, edge: Edge) {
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
	}

	return { context, openContext, onContextMenuCapture, onEdgeContextMenu };
}

export default function GraphContextMenu({
	graphId,
	context,
	onAddComment,
	onRestoreFocus,
	children,
}: {
	graphId: string | null;
	context: GraphMenuContext | null;
	onAddComment: (position: XYPosition) => void;
	onRestoreFocus: () => void;
	children: ReactNode;
}) {
	const mutate = useGraphStore((state) => state.mutate);
	return (
		<ContextMenu.Root key={graphId}>
			<ContextMenu.Trigger>{children}</ContextMenu.Trigger>
			{context && context.graphId === graphId && (
				<ContextMenu.Content
					size="1"
					onCloseAutoFocus={(event) => {
						event.preventDefault();
						onRestoreFocus();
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
							<ContextMenu.Item onSelect={() => onAddComment(context.position)}>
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
	);
}
