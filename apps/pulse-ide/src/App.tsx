import { useEffect, useState } from "react";
import { useApplicationShortcuts } from "./app/shortcuts/useApplicationShortcuts";
import { useBuildEvents } from "./features/build/useBuildEvents";
import { useSerialPorts } from "./features/devices/useSerialPorts";
import { useGraphStore } from "./features/graph-editor/graph.store";
import { useCatalogStore } from "./features/node-catalog/catalog.store";
import { useOutputStore } from "./features/output/output.store";
import { useProjectEvents } from "./features/project/useProjectEvents";
import { useProjectTitle } from "./features/project/useProjectTitle";
import { useSerialMonitorEvents } from "./features/serial-monitor/useSerialMonitorEvents";
import LeftActivityBar from "./layouts/components/LeftActivityBar.tsx";
import RightActivityBar from "./layouts/components/RightActivityBar.tsx";
import StatusBar from "./layouts/components/StatusBar.tsx";
import TitleBar from "./layouts/components/TitleBar.tsx";
import WorkbenchLayout, { type LeftPanel } from "./layouts/WorkbenchLayout";

export default function App() {
	useProjectEvents();
	useProjectTitle();
	const transitioning = useGraphStore((state) => state.transitioning);
	useBuildEvents();
	useSerialPorts();
	useSerialMonitorEvents();
	useApplicationShortcuts();
	const loadCatalog = useCatalogStore((state) => state.loadCatalog);
	useEffect(() => {
		void loadCatalog();
	}, [loadCatalog]);
	const variables = useGraphStore((state) => state.variables);
	const [leftPanel, setLeftPanel] = useState<LeftPanel | null>("nodes");
	function toggleLeftPanel(panel: LeftPanel) {
		setLeftPanel((current) => (current === panel ? null : panel));
	}
	const [inspectorOpen, setInspectorOpen] = useState(true);
	const outputOpen = useOutputStore((state) => state.open);
	const outputTool = useOutputStore((state) => state.activeTool);
	const toggleOutput = useOutputStore((state) => state.toggle);

	return (
		<main
			inert={transitioning}
			className="pulse-workbench select-none flex h-screen flex-col overflow-hidden bg-linear-to-br from-ui-accent-10/15 bg-ui-background"
		>
			<TitleBar />
			<div className="flex min-h-0 flex-1 items-stretch">
				<LeftActivityBar
					nodesOpen={leftPanel === "nodes"}
					variablesOpen={leftPanel === "variables"}
					projectOpen={leftPanel === "project"}
					runOpen={outputOpen && outputTool === "run"}
					serialMonitorOpen={outputOpen && outputTool === "serial-monitor"}
					errorsOpen={outputOpen && outputTool === "errors"}
					onToggleErrors={() => toggleOutput("errors")}
					onToggleSerialMonitor={() => toggleOutput("serial-monitor")}
					onToggleNodes={() => toggleLeftPanel("nodes")}
					onToggleVariables={() => toggleLeftPanel("variables")}
					onToggleProject={() => toggleLeftPanel("project")}
					onToggleRun={() => toggleOutput("run")}
				/>
				<div className="min-h-0 min-w-0 flex-1">
					<WorkbenchLayout
						leftPanel={leftPanel}
						variables={variables}
						onSelectVariable={() => setInspectorOpen(true)}
						inspectorOpen={inspectorOpen}
						outputOpen={outputOpen}
					/>
				</div>
				<RightActivityBar
					inspectorOpen={inspectorOpen}
					onToggleInspector={() => setInspectorOpen((open) => !open)}
				/>
			</div>
			<StatusBar />
		</main>
	);
}
