import { useReactFlow, ViewportPortal, type XYPosition } from "@xyflow/react";
import { type PointerEvent, useEffect, useRef, useState } from "react";
import type { GraphComment } from "./graph.api";
import { useGraphStore } from "./graph.store";

export type CommentPreview =
	| {
			type: "move";
			id: string;
			position: XYPosition;
			nodes: Map<string, XYPosition>;
	  }
	| { type: "resize"; id: string; width: number; height: number };

export function useAddGraphComment() {
	const { getNodesBounds } = useReactFlow();

	function addComment(position: XYPosition, includeSelection = false) {
		const state = useGraphStore.getState();
		const selected = includeSelection
			? state.nodes.filter((node) => node.selected)
			: [];
		const bounds = selected.length
			? getNodesBounds(selected.map(({ id }) => id))
			: null;
		void state.mutate({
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

	return addComment;
}

function commentSize(comment: GraphComment, dx: number, dy: number) {
	return {
		width: Math.max(100, comment.width + dx),
		height: Math.max(52, comment.height + dy),
	};
}

interface CommentDrag {
	type: CommentPreview["type"];
	comment: GraphComment;
	pointerId: number;
	element: HTMLButtonElement;
	start: XYPosition;
	nodes: Map<string, XYPosition>;
	moved: boolean;
}

export default function GraphComments({
	preview,
	onPreview,
}: {
	preview: CommentPreview | null;
	onPreview: (preview: CommentPreview | null) => void;
}) {
	const comments = useGraphStore((state) => state.comments);
	const { getNodes, screenToFlowPosition } = useReactFlow();
	const drag = useRef<CommentDrag | null>(null);
	const [editing, setEditing] = useState<string | null>(null);
	const titleInput = useRef<HTMLInputElement>(null);
	const cancelRename = useRef(false);
	const pending = useRef(false);

	useEffect(() => {
		function cancel(event: KeyboardEvent) {
			const current = drag.current;
			if (event.key !== "Escape" || !current) return;
			event.preventDefault();
			drag.current = null;
			current.element.releasePointerCapture(current.pointerId);
			onPreview(null);
		}
		window.addEventListener("keydown", cancel, true);
		return () => {
			window.removeEventListener("keydown", cancel, true);
			if (drag.current || pending.current) onPreview(null);
			drag.current = null;
			pending.current = false;
		};
	}, [onPreview]);

	useEffect(() => {
		if (editing) {
			titleInput.current?.focus({ preventScroll: true });
			titleInput.current?.select();
		}
	}, [editing]);

	function editTitle(id: string) {
		cancelRename.current = false;
		setEditing(id);
	}

	function start(
		event: PointerEvent<HTMLButtonElement>,
		comment: GraphComment,
		type: CommentPreview["type"],
	) {
		const state = useGraphStore.getState();
		if (
			event.button !== 0 ||
			drag.current ||
			pending.current ||
			state.status !== "ready" ||
			state.openingProject ||
			state.transitioning
		)
			return;
		event.stopPropagation();
		const origin = comment.position;
		const nodes =
			type === "move"
				? getNodes().filter((node) => {
						const { x, y } = node.position;
						const width = node.measured?.width ?? node.width ?? 0;
						const height = node.measured?.height ?? node.height ?? 0;
						return (
							x >= origin.x &&
							y >= origin.y &&
							x + width <= origin.x + comment.width &&
							y + height <= origin.y + comment.height
						);
					})
				: [];
		event.currentTarget.setPointerCapture(event.pointerId);
		drag.current = {
			type,
			comment,
			pointerId: event.pointerId,
			element: event.currentTarget,
			start: screenToFlowPosition({ x: event.clientX, y: event.clientY }),
			nodes: new Map(nodes.map(({ id, position }) => [id, position])),
			moved: false,
		};
	}

	function nextPreview(
		event: PointerEvent<HTMLButtonElement>,
		current: CommentDrag,
	): CommentPreview {
		const cursor = screenToFlowPosition({ x: event.clientX, y: event.clientY });
		const dx = cursor.x - current.start.x;
		const dy = cursor.y - current.start.y;
		if (current.type === "resize")
			return {
				type: "resize",
				id: current.comment.id,
				...commentSize(current.comment, dx, dy),
			};
		return {
			type: "move",
			id: current.comment.id,
			position: {
				x: current.comment.position.x + dx,
				y: current.comment.position.y + dy,
			},
			nodes: new Map(
				Array.from(current.nodes, ([id, { x, y }]) => [
					id,
					{ x: x + dx, y: y + dy },
				]),
			),
		};
	}

	function move(event: PointerEvent<HTMLButtonElement>) {
		const current = drag.current;
		if (current?.pointerId !== event.pointerId) return;
		current.moved = true;
		onPreview(nextPreview(event, current));
	}

	function finish(event: PointerEvent<HTMLButtonElement>, cancelled = false) {
		const current = drag.current;
		if (current?.pointerId !== event.pointerId) return;
		drag.current = null;
		if (cancelled || !current.moved) {
			onPreview(null);
			return;
		}
		const next = nextPreview(event, current);
		pending.current = true;
		onPreview(next);
		void useGraphStore
			.getState()
			.mutate(
				next.type === "resize"
					? {
							type: "resizeComment",
							id: next.id,
							width: next.width,
							height: next.height,
						}
					: {
							type: "moveComment",
							id: next.id,
							position: next.position,
							nodeIds: [...next.nodes.keys()],
						},
			)
			.finally(() => {
				if (pending.current) {
					pending.current = false;
					onPreview(null);
				}
			});
	}

	return (
		<ViewportPortal>
			{comments.map((comment) => {
				const active = preview?.id === comment.id ? preview : null;
				const position =
					active?.type === "move" ? active.position : comment.position;
				const size = active?.type === "resize" ? active : comment;
				return (
					<div
						key={comment.id}
						className="pointer-events-none absolute rounded-ui-2 border border-dashed border-ui-gray-8"
						style={{
							left: position.x,
							top: position.y,
							width: size.width,
							height: size.height,
						}}
					>
						{editing === comment.id ? (
							<input
								aria-label="Comment title"
								ref={titleInput}
								defaultValue={comment.title}
								className="nodrag nopan nokey pointer-events-auto h-7 max-w-full rounded-t-ui-2 bg-ui-panel px-ui-2 text-xs text-ui-foreground outline-none focus-visible:ring-1 focus-visible:ring-ui-accent"
								onBlur={(event) => {
									const title = event.currentTarget.value.trim();
									if (!cancelRename.current && title && title !== comment.title)
										void useGraphStore
											.getState()
											.mutate({ type: "renameComment", id: comment.id, title });
									setEditing(null);
								}}
								onKeyDown={(event) => {
									if (event.key === "Escape") {
										event.preventDefault();
										cancelRename.current = true;
										event.currentTarget.blur();
									} else if (event.key === "Enter") {
										event.preventDefault();
										event.currentTarget.blur();
									}
								}}
							/>
						) : (
							<button
								type="button"
								data-graph-comment={comment.id}
								title="Drag to move · Double-click to rename"
								className="nodrag nopan nokey pointer-events-auto h-7 max-w-full cursor-grab touch-none truncate rounded-tl-ui-2 rounded-br-ui-2 bg-ui-panel px-ui-2 text-left text-xs text-ui-muted hover:text-ui-foreground active:cursor-grabbing"
								onPointerDown={(event) => start(event, comment, "move")}
								onPointerMove={move}
								onPointerUp={(event) => finish(event)}
								onPointerCancel={(event) => finish(event, true)}
								onLostPointerCapture={(event) => finish(event, true)}
								onDoubleClick={() => editTitle(comment.id)}
								onKeyDown={(event) => {
									if (event.key === "F2" || event.key === "Enter") {
										event.preventDefault();
										editTitle(comment.id);
									}
								}}
							>
								{comment.title}
							</button>
						)}
						<button
							type="button"
							aria-label="Resize comment"
							title="Drag to resize"
							className="nodrag nopan nokey pointer-events-auto absolute bottom-0 right-0 flex size-4 cursor-nwse-resize touch-none items-center justify-center rounded-br-ui-2 text-ui-muted hover:bg-ui-panel hover:text-ui-foreground focus-visible:outline-ui-accent"
							onPointerDown={(event) => start(event, comment, "resize")}
							onPointerMove={move}
							onPointerUp={(event) => finish(event)}
							onPointerCancel={(event) => finish(event, true)}
							onLostPointerCapture={(event) => finish(event, true)}
							onKeyDown={(event) => {
								const dx =
									event.key === "ArrowLeft"
										? -8
										: event.key === "ArrowRight"
											? 8
											: 0;
								const dy =
									event.key === "ArrowUp"
										? -8
										: event.key === "ArrowDown"
											? 8
											: 0;
								if ((!dx && !dy) || drag.current || pending.current) return;
								event.preventDefault();
								void useGraphStore.getState().mutate({
									type: "resizeComment",
									id: comment.id,
									...commentSize(comment, dx, dy),
								});
							}}
						>
							<span
								aria-hidden="true"
								className="size-2 border-b border-r border-current"
							/>
						</button>
					</div>
				);
			})}
		</ViewportPortal>
	);
}
