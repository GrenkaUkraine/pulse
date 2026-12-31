import { XMarkIcon } from "@heroicons/react/24/outline";
import { ScrollArea, Text } from "@radix-ui/themes";
import { useReactFlow } from "@xyflow/react";
import { useShallow } from "zustand/react/shallow";
import { cn } from "../../shared/lib/cn";
import { ToolbarButton } from "../../shared/ui/ToolbarButton";
import { useGraphStore } from "../graph-editor/graph.store";
import { focusGraphNodes } from "../graph-editor/graph-focus";
import type { VariableDefinition } from "./variable.types";

export default function VariableReferences({
	variable,
	onClose,
}: {
	variable: VariableDefinition;
	onClose: () => void;
}) {
	const references = useGraphStore(
		useShallow((state) =>
			state.nodes.filter(({ data }) => data.variableId === variable.id),
		),
	);
	const { fitView } = useReactFlow();
	return (
		<section
			className="min-h-0 shrink-0 border-t border-ui-border pt-ui-2"
			aria-label={`References to ${variable.name}`}
		>
			<div className="flex items-center justify-between gap-ui-2">
				<Text
					size="1"
					weight="medium"
					className="min-w-0 truncate"
					title={variable.name}
				>
					References to {variable.name}
				</Text>
				<ToolbarButton
					icon={XMarkIcon}
					aria-label="Close references"
					title="Close references"
					size="1"
					onClick={onClose}
				/>
			</div>
			<ScrollArea type="auto" scrollbars="vertical" className="max-h-32">
				{references.length === 0 ? (
					<Text as="p" size="1" className="py-ui-2 text-ui-muted">
						No references.
					</Text>
				) : (
					<ul className="flex flex-col gap-ui-1">
						{references.map((node) => (
							<li key={node.id}>
								<button
									type="button"
									aria-pressed={Boolean(node.selected)}
									className={cn(
										"flex w-full min-w-0 items-center justify-between gap-ui-2 rounded-ui-1 px-ui-2 py-ui-1 text-left text-xs hover:bg-ui-gray-4 focus-visible:ring-2 focus-visible:ring-ui-accent",
										node.selected && "bg-ui-accent-3",
									)}
									onClick={() => focusGraphNodes([node.id], fitView)}
								>
									<span className="truncate">{node.data.title}</span>
									<span className="shrink-0 text-[10px] text-ui-muted">
										{node.data.typeId.startsWith("variable.set.")
											? "Setter"
											: "Getter"}
									</span>
								</button>
							</li>
						))}
					</ul>
				)}
			</ScrollArea>
		</section>
	);
}
