import { ReactFlowProvider } from "@xyflow/react";
import { Group, Panel, Separator } from "react-resizable-panels";
import GraphEditor from "../features/graph-editor/GraphEditor";
import Inspector from "../features/graph-editor/Inspector/Inspector";
import NodePalette from "../features/node-catalog/NodePalette";
import OutputPanel from "../features/output/OutputPanel";
import VariablesPanel from "../features/variables/VariablesPanel";
import type { VariableDefinition } from "../features/variables/variable.types";
import { cn } from "../shared/lib/cn";

export type LeftPanel = "nodes" | "variables";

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
									) : (
										<VariablesPanel
											variables={variables}
											onSelect={onSelectVariable}
										/>
									)}
								</Panel>
								<PanelSeparator
									label={
										leftPanel === "nodes"
											? "Resize node palette"
											: "Resize variables panel"
									}
								/>
							</>
						)}
						<Panel id="workspace" minSize="240px">
							<GraphEditor />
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
