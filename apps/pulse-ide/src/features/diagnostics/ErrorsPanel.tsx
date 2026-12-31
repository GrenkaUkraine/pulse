import { Badge, Text } from "@radix-ui/themes";
import { useGraphStore } from "../graph-editor/graph.store";
import DiagnosticItem from "./DiagnosticItem";
import type { GraphDiagnostic } from "./diagnostics.types";

export default function ErrorsPanel({
	onSelect,
}: {
	onSelect: (diagnostic: GraphDiagnostic) => void;
}) {
	const diagnostics = useGraphStore((state) => state.diagnostics);
	const nodes = useGraphStore((state) => state.nodes);
	const projectId = useGraphStore((state) => state.graphId);
	const activeGraphId = useGraphStore(
		(state) => state.activeRoutine ?? state.graphId,
	);
	const routines = useGraphStore((state) => state.routines);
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
					const active = diagnostic.graphId === activeGraphId;
					const affected = active
						? diagnostic.nodeIds.flatMap((id) => {
								const node = nodes.find((item) => item.id === id);
								return node ? [node] : [];
							})
						: [];
					const primary = affected.find(
						({ id }) => id === diagnostic.nodeIds[0],
					);
					const routine = routines.find(({ id }) => id === diagnostic.graphId);
					const graphTitle =
						diagnostic.graphId === projectId ? "Main Graph" : routine?.name;
					const port = primary?.data.pins.find(
						(pin) => pin.id === diagnostic.portId,
					);
					return (
						<DiagnosticItem
							key={`${diagnostic.graphId}:${diagnostic.code}:${diagnostic.nodeIds.join(",")}:${diagnostic.portId ?? ""}`}
							diagnostic={diagnostic}
							nodeTitle={
								[graphTitle, ...affected.map((node) => node.data.title)]
									.filter(Boolean)
									.join(" / ") || "Project"
							}
							portTitle={
								primary
									? (port?.title ?? diagnostic.portId ?? undefined)
									: undefined
							}
							onSelect={graphTitle ? () => onSelect(diagnostic) : undefined}
						/>
					);
				})}
			</div>
		</>
	);
}
