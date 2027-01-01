import { ReactFlowProvider } from "@xyflow/react";
import { useCallback, useEffect, useState } from "react";
import { Group, Panel, Separator } from "react-resizable-panels";
import type { GraphDiagnostic } from "../features/diagnostics/diagnostics.types";
import GraphEditor from "../features/graph-editor/GraphEditor";
import {
	selectActiveRoutine,
	useGraphStore,
} from "../features/graph-editor/graph.store";
import type { GraphFocusRequest } from "../features/graph-editor/graph-focus";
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
	onInspectItem: () => void;
	inspectorOpen: boolean;
	outputOpen: boolean;
}

export default function WorkbenchLayout({
	leftPanel,
	variables,
	onInspectItem,
	inspectorOpen,
	outputOpen,
}: WorkbenchLayoutProps) {
	const graphId = useGraphStore((state) => state.graphId);
	const openRoutine = useGraphStore((state) => state.openRoutine);
	const active = useGraphStore(selectActiveRoutine);
	const [focusRequest, setFocusRequest] = useState<GraphFocusRequest | null>(
		null,
	);
	const clearFocusRequest = useCallback((request: GraphFocusRequest) => {
		setFocusRequest((current) => (current === request ? null : current));
	}, []);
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

	async function showDiagnostic(diagnostic: GraphDiagnostic) {
		const initial = useGraphStore.getState();
		if (
			!initial.graphId ||
			initial.transitioning ||
			initial.status !== "ready" ||
			initial.saving
		)
			return;
		const routineId =
			diagnostic.graphId === initial.graphId ? null : diagnostic.graphId;
		if (routineId && !initial.routines.some(({ id }) => id === routineId))
			return;
		if (routineId !== initial.activeRoutine && !(await openRoutine(routineId)))
			return;
		const current = useGraphStore.getState();
		if (
			current.graphId !== initial.graphId ||
			current.activeRoutine !== routineId
		)
			return;
		setSelectedFile(null);
		setFocusRequest({
			graphId: diagnostic.graphId,
			nodeIds: diagnostic.nodeIds,
		});
	}

	async function showProjectGraph(id: string | null) {
		const initial = useGraphStore.getState();
		const event = initial.routines.find(
			(routine) => routine.id === id && routine.section === "events",
		);
		if (
			!(await openRoutine(event && !event.eventProcessing?.enabled ? null : id))
		)
			return;
		const current = useGraphStore.getState();
		if (current.graphId !== initial.graphId) return;
		setSelectedFile(null);
		if (event && current.graphId && current.activeRoutine === null) {
			const node = current.nodes.find(
				(node) => node.data.typeId === `routine.on.${event.id}`,
			);
			if (node)
				setFocusRequest({ graphId: current.graphId, nodeIds: [node.id] });
		}
	}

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
											onSelectItem={onInspectItem}
											onUseGraph={() => setSelectedFile(null)}
											onOpenGraph={(id) => {
												useGraphStore.getState().selectProjectItem(null);
												setFocusRequest(null);
												void showProjectGraph(id);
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
											onSelect={onInspectItem}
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
										<GraphEditor
											focusRequest={focusRequest}
											onFocusHandled={clearFocusRequest}
										/>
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
							<OutputPanel
								onSelectDiagnostic={(diagnostic) =>
									void showDiagnostic(diagnostic)
								}
							/>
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
