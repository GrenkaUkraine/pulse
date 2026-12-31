import { VariableIcon } from "@heroicons/react/24/outline";
import { ContextMenu } from "@radix-ui/themes";
import { cn } from "../../shared/lib/cn";
import { useGraphStore } from "../graph-editor/graph.store";
import { useCatalogStore } from "../node-catalog/catalog.store";
import {
	storageLabels,
	type VariableDefinition,
	type VariableOperation,
} from "./variable.types";
import { variableDragData, variableDragType } from "./variable-drag";

interface VariableListItemProps {
	variable: VariableDefinition;
	selected: boolean;
	onSelect: () => void;
	onDelete: () => void;
	onFindReferences?: () => void;
	onAddNode: (operation: VariableOperation) => void;
}

export default function VariableListItem({
	variable,
	selected,
	onSelect,
	onDelete,
	onFindReferences,
	onAddNode,
}: VariableListItemProps) {
	const type = useCatalogStore((state) => state.dataTypes?.[variable.dataType]);
	const value =
		variable.dataType === "string"
			? JSON.stringify(variable.initialValue)
			: variable.dataType === "int"
				? variable.initialValue.int
				: String(variable.initialValue);
	return (
		<li>
			<ContextMenu.Root>
				<ContextMenu.Trigger>
					<button
						type="button"
						aria-pressed={selected}
						draggable
						title={
							variable.storage === "variable"
								? "Drag to add Getter · Shift+drag to add Setter"
								: "Drag to add Getter"
						}
						onDragStart={(event) => {
							const graph = useGraphStore.getState();
							if (
								!graph.graphId ||
								graph.status !== "ready" ||
								graph.openingProject ||
								graph.transitioning
							) {
								event.preventDefault();
								return;
							}
							event.dataTransfer.effectAllowed = "copy";
							event.dataTransfer.setData(
								variableDragType,
								variableDragData(
									graph.graphId,
									variable.id,
									event.shiftKey && variable.storage === "variable"
										? "set"
										: "get",
								),
							);
						}}
						onClick={onSelect}
						onContextMenu={onSelect}
						onDoubleClick={() => onAddNode("get")}
						className={cn(
							"flex w-full min-w-0 items-start gap-ui-2 rounded-ui-2 p-ui-2 text-left outline-none hover:bg-ui-gray-4 focus-visible:ring-2 focus-visible:ring-ui-accent",
							selected && "bg-ui-accent-3",
						)}
					>
						<VariableIcon
							aria-hidden="true"
							className="mt-0.5 size-4 shrink-0"
							style={{ color: type?.color }}
						/>
						<div className="flex min-w-0 flex-1 flex-col gap-ui-1">
							<div className="flex min-w-0 flex-wrap items-baseline gap-x-ui-2 gap-y-ui-1">
								<span className="min-w-0 break-all text-xs text-ui-foreground">
									{variable.name}
								</span>
								<span className="text-[10px]" style={{ color: type?.color }}>
									{type?.title ?? variable.dataType}
								</span>
								{variable.storage !== "variable" && (
									<span className="text-[10px] text-ui-muted">
										{storageLabels[variable.storage]}
									</span>
								)}
							</div>
							<span className="break-words text-xs text-ui-muted">
								Initial value:{" "}
								<span className="text-ui-foreground">{value}</span>
							</span>
						</div>
					</button>
				</ContextMenu.Trigger>
				<ContextMenu.Content>
					<ContextMenu.Item onSelect={() => onAddNode("get")}>
						Add Getter
					</ContextMenu.Item>
					{variable.storage === "variable" && (
						<ContextMenu.Item onSelect={() => onAddNode("set")}>
							Add Setter
						</ContextMenu.Item>
					)}
					<ContextMenu.Separator />
					<ContextMenu.Item
						disabled={!onFindReferences}
						onSelect={onFindReferences}
					>
						Find References
					</ContextMenu.Item>
					<ContextMenu.Separator />
					<ContextMenu.Item color="red" onSelect={onDelete}>
						Delete
					</ContextMenu.Item>
				</ContextMenu.Content>
			</ContextMenu.Root>
		</li>
	);
}
