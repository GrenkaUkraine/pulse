import { Badge, Text } from "@radix-ui/themes";
import { useReactFlow } from "@xyflow/react";
import { useGraphStore } from "../graph-editor/graph.store";
import DiagnosticItem from "./DiagnosticItem";

export default function ErrorsPanel() {
	const diagnostics = useGraphStore((state) => state.diagnostics);
	const nodes = useGraphStore((state) => state.nodes);
	const edges = useGraphStore((state) => state.edges);
	const onEdgesChange = useGraphStore((state) => state.onEdgesChange);
	const onNodesChange = useGraphStore((state) => state.onNodesChange);
	const { fitView } = useReactFlow();
	function focusNodes(ids: string[]) {
		onEdgesChange(
			edges.map((edge) => ({ type: "select", id: edge.id, selected: false })),
		);
		onNodesChange(
			nodes.map((node) => ({
				type: "select",
				id: node.id,
				selected: ids.includes(node.id),
			})),
		);
		void fitView({
			nodes: ids.map((id) => ({ id })),
			padding: 0.5,
			maxZoom: 1.25,
			duration: 200,
		});
	}
	return (
		<>
			<div className="flex shrink-0 items-center gap-ui-3 border-b border-ui-border px-ui-3 py-ui-2">
				<Text size="2" weight="medium">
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
									? () => focusNodes(affected.map((node) => node.id))
									: undefined
							}
						/>
					);
				})}
			</div>
		</>
	);
}
