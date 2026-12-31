import { ReactFlowProvider } from "@xyflow/react";
import { useEffect, useState } from "react";
import { Group, Panel, Separator } from "react-resizable-panels";
import GraphEditor from "../features/graph-editor/GraphEditor";
import {
	selectActiveRoutine,
	useGraphStore,
} from "../features/graph-editor/graph.store";
import Inspector from "../features/graph-editor/Inspector/Inspector";
import NodePalette from "../features/node-catalog/NodePalette";
import OutputPanel from "../features/output/OutputPanel";
import GeneratedFileViewer from "../features/project-explorer/GeneratedFileViewer";
import { useGeneratedFiles } from "../features/project-explorer/generated-files";
import ProjectExplorer from "../features/project-explorer/ProjectExplorer";
import VariablesPanel from "../features/variables/VariablesPanel";
import type { VariableDefinition } from "../features/variables/variable.types";
import { cn } from "../shared/lib/cn";

export type LeftPanel = "nodes" | "variables" | "project";

const panelResizeLabel: Record<LeftPanel, string> = {
	nodes: "Resize node palette",
	variables: "Resize variables panel",
	project: "Resize project panel",
};

interface WorkbenchLayoutProps {
	leftPanel: LeftPanel | null;
	variables: VariableDefinition[];
	onSelectVariable: () => void;
	inspectorOpen: boolean;
	outputOpen: boolean;
}

export default function WorkbenchLayout({
	leftPanel,
	variables,
	onSelectVariable,
	inspectorOpen,
	outputOpen,
}: WorkbenchLayoutProps) {
	const graphId = useGraphStore((state) => state.graphId);
	const openRoutine = useGraphStore((state) => state.openRoutine);
	const active = useGraphStore(selectActiveRoutine);
	const [showGenerated, setShowGenerated] = useState(false);
	const [selectedFile, setSelectedFile] = useState<{
		graphId: string;
		routineId: string | undefined;
		path: string;
	} | null>(null);
	const activePath =
		showGenerated &&
		selectedFile?.graphId === graphId &&
		selectedFile?.routineId === active?.id
			? selectedFile.path
			: null;
	const preview = useGeneratedFiles(
		showGenerated && (leftPanel === "project" || activePath !== null),
	);
	useEffect(() => {
		setSelectedFile((file) =>
			file?.graphId === graphId && file?.routineId === active?.id ? file : null,
		);
	}, [active?.id, graphId]);

	return (
		<ReactFlowProvider>
			<Group orientation="vertical" className="h-full min-h-0">
				<Panel id="editor-area" minSize="240px">
					<Group orientation="horizontal" className="h-full min-h-0">
						{leftPanel && (
							<>
								<Panel
									id="library"
									defaultSize="220px"
									minSize="160px"
									maxSize="40%"
								>
									{leftPanel === "nodes" ? (
										<NodePalette />
									) : leftPanel === "project" ? (
										<ProjectExplorer
											showGenerated={showGenerated}
											onShowGenerated={(show) => {
												setShowGenerated(show);
												if (!show) setSelectedFile(null);
											}}
											preview={preview}
											activePath={activePath}
											onOpenGraph={(id) => {
												setSelectedFile(null);
												void openRoutine(id);
											}}
											onOpenFile={(path) => {
												if (graphId)
													setSelectedFile({
														graphId,
														routineId: active?.id,
														path,
													});
											}}
										/>
									) : (
										<VariablesPanel
											variables={variables}
											onSelect={onSelectVariable}
										/>
									)}
								</Panel>
								<PanelSeparator label={panelResizeLabel[leftPanel]} />
							</>
						)}
						<Panel id="workspace" minSize="240px">
							<div className="relative h-full">
								<div
									inert={activePath !== null}
									className={cn(
										"flex h-full min-h-0 flex-col",
										activePath !== null && "invisible",
									)}
								>
									{active && (
										<div className="shrink-0 truncate px-ui-2 pb-ui-2 text-xs text-ui-muted">
											{active.section === "events" ? "Events" : "Functions"} /{" "}
											{active.name}
										</div>
									)}
									<div className="min-h-0 flex-1">
										<GraphEditor />
									</div>
								</div>
								{activePath !== null && (
									<div className="absolute inset-0">
										<GeneratedFileViewer
											key={activePath}
											path={activePath}
											preview={preview}
											onClose={() => setSelectedFile(null)}
										/>
									</div>
								)}
							</div>
						</Panel>
						{inspectorOpen && (
							<>
								<PanelSeparator label="Resize node inspector" />
								<Panel
									id="inspector"
									defaultSize="240px"
									minSize="160px"
									maxSize="40%"
								>
									<Inspector />
								</Panel>
							</>
						)}
					</Group>
				</Panel>
				{outputOpen && (
					<>
						<PanelSeparator direction="vertical" label="Resize tool panel" />
						<Panel
							id="output"
							defaultSize="180px"
							minSize="100px"
							maxSize="60%"
						>
							<OutputPanel />
						</Panel>
					</>
				)}
			</Group>
		</ReactFlowProvider>
	);
}

interface PanelSeparatorProps {
	direction?: "horizontal" | "vertical";
	label: string;
}

function PanelSeparator({
	direction = "horizontal",
	label,
}: PanelSeparatorProps) {
	return (
		<Separator
			aria-label={label}
			className={cn(
				"focus-visible:bg-ui-accent",
				direction === "vertical" ? "h-1" : "w-1",
			)}
		/>
	);
}
