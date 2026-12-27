import { useEffect, useState } from "react";
import { useApplicationShortcuts } from "./app/shortcuts/useApplicationShortcuts";
import { useBuildStore } from "./features/build/build.store";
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
import WorkbenchLayout from "./layouts/WorkbenchLayout";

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
	const [nodesOpen, setNodesOpen] = useState(true);
	const [inspectorOpen, setInspectorOpen] = useState(true);
	const outputOpen = useOutputStore((state) => state.open);
	const outputTab = useOutputStore((state) => state.activeTab);
	const showOutput = useOutputStore((state) => state.show);
	const toggleOutput = useOutputStore((state) => state.toggle);
	const buildReveal = useBuildStore((state) => state.revealSequence);
	useEffect(() => {
		if (buildReveal > 0) showOutput("build");
	}, [buildReveal, showOutput]);

	return (
		<main
			inert={transitioning}
			className="flex h-screen flex-col overflow-hidden bg-linear-to-br from-ui-accent-10/15 bg-ui-background"
		>
			<TitleBar />
			<div className="flex min-h-0 flex-1 items-stretch">
				<LeftActivityBar
					nodesOpen={nodesOpen}
					outputOpen={outputOpen && outputTab === "build"}
					serialMonitorOpen={outputOpen && outputTab === "serial-monitor"}
					onToggleSerialMonitor={() => toggleOutput("serial-monitor")}
					onToggleNodes={() => setNodesOpen((open) => !open)}
					onToggleOutput={() => toggleOutput("build")}
				/>
				<div className="min-h-0 min-w-0 flex-1">
					<WorkbenchLayout
						nodesOpen={nodesOpen}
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
