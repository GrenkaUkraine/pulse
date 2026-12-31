import {
	ChevronRightIcon,
	MagnifyingGlassIcon,
} from "@heroicons/react/24/outline";
import { Popover, ScrollArea, TextField } from "@radix-ui/themes";
import { type HandleType, useStoreApi, type XYPosition } from "@xyflow/react";
import { type KeyboardEvent, useEffect, useId, useRef, useState } from "react";
import { getNodeIcon, nodeIconColors } from "../../shared/icons/node-icons";
import { cn } from "../../shared/lib/cn";
import type { PinType } from "../node-catalog/catalog.api";
import {
	recentNodeLimit,
	useCatalogStore,
} from "../node-catalog/catalog.store";
import { canConnectPins, findNodePin } from "./connection-preview";
import { useGraphStore } from "./graph.store";
import {
	hasGraphClipboard,
	pasteGraphSelection,
	setGraphSelection,
} from "./graph-clipboard";
import type { NodeDefinition, NodePinDefinition } from "./node.types";
import { resolveNodePins } from "./pin-groups";

export interface NodeCreationRequest {
	graphId: string;
	client: XYPosition;
	position: XYPosition;
	from?: { nodeId: string; portId: string };
	wire?: { start: XYPosition; fromType: HandleType; pinType?: PinType };
}

interface Choice {
	node: NodeDefinition;
	pin?: NodePinDefinition;
	showPort: boolean;
}

function groupChoices(choices: Choice[]) {
	const categories = new Map<
		string,
		{ id: string; title: string; choices: Choice[] }
	>();
	for (const choice of choices) {
		const { id, title } = choice.node.category;
		let category = categories.get(id);
		if (!category) {
			category = { id, title, choices: [] };
			categories.set(id, category);
		}
		category.choices.push(choice);
	}
	return [...categories.values()];
}

export default function NodeCreationMenu({
	request,
	onClose,
}: {
	request: NodeCreationRequest;
	onClose: () => void;
}) {
	const flow = useStoreApi();
	const definitions = useCatalogStore((state) => state.definitions);
	const recentNodeIds = useCatalogStore((state) => state.recentNodeIds);
	const origin = useGraphStore((state) =>
		findNodePin(
			state.nodes.find((node) => node.id === request.from?.nodeId),
			request.from?.portId,
		),
	);
	const [query, setQuery] = useState("");
	const [selected, setSelected] = useState(0);
	const [expandedCategories, setExpandedCategories] = useState<string[]>([]);
	const submitting = useRef(false);
	const input = useRef<HTMLInputElement>(null);
	const content = useRef<HTMLDivElement>(null);
	const list = useRef<HTMLDivElement>(null);
	const listId = useId();
	useEffect(() => {
		function dismiss(event: PointerEvent) {
			if (content.current && !event.composedPath().includes(content.current))
				onClose();
		}
		window.addEventListener("pointerdown", dismiss, true);
		return () => window.removeEventListener("pointerdown", dismiss, true);
	}, [onClose]);
	const search = query.toLowerCase().trim();
	const words = search.split(/\s+/);
	const matches: Choice[] = definitions.flatMap((node) => {
		const description = [
			node.title,
			node.category.title,
			node.description,
			node.id,
		]
			.join(" ")
			.toLowerCase();
		const pins: (NodePinDefinition | undefined)[] = request.from
			? origin
				? resolveNodePins(node, {}).filter((pin) =>
						origin.direction === "output"
							? canConnectPins(origin, pin)
							: canConnectPins(pin, origin),
					)
				: []
			: [undefined];
		return pins
			.filter((pin) => {
				const text =
					`${description} ${pin?.title ?? pin?.id ?? ""}`.toLowerCase();
				return words.every((word) => text.includes(word));
			})
			.map((pin) => ({ node, pin, showPort: pins.length > 1 }));
	});
	const recentIds = recentNodeIds
		.filter((id) => matches.some(({ node }) => node.id === id))
		.slice(0, recentNodeLimit);
	const recent = recentIds.flatMap((id) =>
		matches
			.filter(({ node }) => node.id === id)
			.map((choice) => ({ ...choice })),
	);
	const categories = request.from ? [] : groupChoices(matches);
	const isExpanded = (id: string) =>
		Boolean(search) || expandedCategories.includes(id);
	const remaining = request.from
		? matches.filter(({ node }) => !recentIds.includes(node.id))
		: [];
	const choices = [
		...recent,
		...remaining,
		...categories
			.filter(({ id }) => isExpanded(id))
			.flatMap((category) => category.choices),
	];
	const index = Math.min(selected, choices.length - 1);

	async function choose(i: number) {
		const choice = choices[i];
		if (!choice || submitting.current) return;
		const state = useGraphStore.getState();
		if (state.graphId !== request.graphId) return;
		submitting.current = true;
		// An empty graph still has its initial fit queued for the first node.
		if (state.nodes.length === 0) flow.setState({ fitViewQueued: false });
		const connection =
			request.from && choice.pin
				? { ...request.from, newPortId: choice.pin.id }
				: undefined;
		if (!connection) onClose();
		try {
			await state.mutate({
				type: "createNode",
				typeId: choice.node.id,
				position: request.position,
				connection,
			});
		} finally {
			if (connection) onClose();
		}
	}

	function toggleCategory(id: string) {
		setExpandedCategories((current) =>
			current.includes(id)
				? current.filter((key) => key !== id)
				: [...current, id],
		);
		setSelected(0);
	}

	function renderChoice(choice: Choice) {
		const { node, pin, showPort } = choice;
		const i = choices.indexOf(choice);
		const Icon = getNodeIcon(node.icon);
		return (
			<button
				key={`${node.id}:${pin?.id ?? ""}`}
				id={`${listId}-${i}`}
				type="button"
				role="option"
				aria-selected={i === index}
				tabIndex={-1}
				className={cn(
					"flex w-full items-center gap-ui-2 rounded-ui-1 px-ui-2 py-ui-1 text-left text-xs",
					i === index && "bg-ui-gray-4",
				)}
				onMouseEnter={() => setSelected(i)}
				onClick={() => void choose(i)}
			>
				<Icon
					aria-hidden="true"
					className={cn("size-4 shrink-0", nodeIconColors[node.kind])}
				/>
				<span className="min-w-0 flex-1 truncate">{node.title}</span>
				{showPort && pin && (
					<span className="max-w-[40%] truncate text-ui-muted">
						{pin.title ?? pin.id}
					</span>
				)}
			</button>
		);
	}

	function handleKey(event: KeyboardEvent<HTMLInputElement>) {
		if (event.nativeEvent.isComposing || choices.length === 0) return;
		if (event.key === "Enter") {
			event.preventDefault();
			void choose(index);
		} else if (event.key === "ArrowDown" || event.key === "ArrowUp") {
			event.preventDefault();
			const offset = event.key === "ArrowDown" ? 1 : -1;
			const next = (index + offset + choices.length) % choices.length;
			setSelected(next);
			list.current
				?.querySelectorAll('[role="option"]')
				[next]?.scrollIntoView({ block: "nearest" });
		}
	}

	return (
		<Popover.Root open onOpenChange={(open) => !open && onClose()}>
			<Popover.Anchor
				aria-hidden="true"
				className="pointer-events-none fixed"
				style={{ left: request.client.x, top: request.client.y }}
			/>
			<Popover.Content
				ref={content}
				aria-label="Add node"
				side="bottom"
				align="start"
				sideOffset={2}
				collisionPadding={8}
				className="w-72 max-w-[var(--radix-popover-content-available-width)]"
				onOpenAutoFocus={(event) => {
					event.preventDefault();
					input.current?.focus({ preventScroll: true });
				}}
				onCloseAutoFocus={(event) => event.preventDefault()}
			>
				<TextField.Root
					ref={input}
					size="1"
					aria-label="Search nodes"
					role="combobox"
					aria-expanded={true}
					aria-controls={listId}
					aria-activedescendant={index >= 0 ? `${listId}-${index}` : undefined}
					placeholder="Search nodes..."
					value={query}
					onChange={(event) => {
						setQuery(event.target.value);
						setSelected(0);
					}}
					onKeyDown={handleKey}
				>
					<TextField.Slot>
						<MagnifyingGlassIcon aria-hidden="true" className="size-3.5" />
					</TextField.Slot>
				</TextField.Root>
				{!request.from && (
					<div className="mt-ui-2 flex gap-ui-1 border-b border-ui-border pb-ui-2">
						<button
							type="button"
							className="rounded-ui-1 px-ui-2 py-ui-1 text-xs hover:bg-ui-gray-4 disabled:opacity-50"
							disabled={!hasGraphClipboard()}
							onClick={() => {
								void pasteGraphSelection(request.position);
								onClose();
							}}
						>
							Paste
						</button>
						<button
							type="button"
							className="rounded-ui-1 px-ui-2 py-ui-1 text-xs hover:bg-ui-gray-4"
							onClick={() => {
								setGraphSelection(true);
								onClose();
							}}
						>
							Select All
						</button>
					</div>
				)}
				<ScrollArea
					type="auto"
					scrollbars="vertical"
					className="mt-ui-2 max-h-[min(19rem,calc(var(--radix-popover-content-available-height)-4rem))]"
				>
					{matches.length === 0 && (
						<p className="px-ui-2 py-ui-3 text-xs text-ui-muted" role="status">
							{request.from && !query.trim()
								? "No compatible nodes"
								: "No nodes found"}
						</p>
					)}
					<div ref={list} id={listId} role="listbox" aria-label="Nodes">
						{!request.from && recent.length > 0 && (
							<fieldset aria-label="Recent" className="mb-ui-2">
								<div className="px-ui-2 py-ui-1 text-xs font-medium text-ui-muted">
									Recent
								</div>
								{recent.map(renderChoice)}
							</fieldset>
						)}
						{request.from && [...recent, ...remaining].map(renderChoice)}
						{categories.map(({ id, title, choices: items }) => {
							const expanded = isExpanded(id);
							return (
								<fieldset key={id} aria-label={title}>
									{search ? (
										<div className="px-ui-2 py-ui-1 text-xs font-medium text-ui-muted">
											{title}
										</div>
									) : (
										<button
											type="button"
											aria-expanded={expanded}
											className="flex w-full items-center gap-ui-1 rounded-ui-1 px-ui-2 py-ui-1 text-left text-xs text-ui-muted hover:bg-ui-gray-4"
											onClick={() => toggleCategory(id)}
										>
											<ChevronRightIcon
												aria-hidden="true"
												className={cn("size-3", expanded && "rotate-90")}
											/>
											{title}
										</button>
									)}
									{expanded && items.map(renderChoice)}
								</fieldset>
							);
						})}
					</div>
				</ScrollArea>
			</Popover.Content>
		</Popover.Root>
	);
}
