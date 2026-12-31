import { Badge, Text } from "@radix-ui/themes";
import { useReactFlow } from "@xyflow/react";
import { useGraphStore } from "../graph-editor/graph.store";
import { focusGraphNodes } from "../graph-editor/graph-focus";
import DiagnosticItem from "./DiagnosticItem";

export default function ErrorsPanel() {
	const diagnostics = useGraphStore((state) => state.diagnostics);
	const nodes = useGraphStore((state) => state.nodes);
	const { fitView } = useReactFlow();
	return (
		<>
			<div className="flex shrink-0 items-center gap-ui-3 px-ui-3 h-12">
				<Text size="2" weight="bold">
					Errors
				</Text>
				<Badge color={diagnostics.length ? "red" : "gray"} variant="soft">
					{diagnostics.length}
				</Badge>
			</div>
			<div className="min-h-0 flex-1 overflow-auto">
				{diagnostics.length === 0 && (
					<p className="p-ui-3 text-xs text-ui-muted">No errors.</p>
				)}
				{diagnostics.map((diagnostic) => {
					const affected = nodes.filter((node) =>
						diagnostic.nodeIds.includes(node.id),
					);
					const primary = nodes.find(
						(node) => node.id === diagnostic.nodeIds[0],
					);
					const port = primary?.data.pins.find(
						(pin) => pin.id === diagnostic.portId,
					);
					return (
						<DiagnosticItem
							key={`${diagnostic.code}:${diagnostic.nodeIds.join(",")}:${diagnostic.portId ?? ""}`}
							diagnostic={diagnostic}
							nodeTitle={
								affected.map((node) => node.data.title).join(" / ") || "Project"
							}
							portTitle={port?.title ?? diagnostic.portId ?? undefined}
							onSelect={
								affected.length
									? () =>
											focusGraphNodes(
												affected.map((node) => node.id),
												fitView,
											)
									: undefined
							}
						/>
					);
				})}
			</div>
		</>
	);
}
