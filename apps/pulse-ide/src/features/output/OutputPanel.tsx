import PanelContainer from "../../shared/ui/PanelContainer.tsx";
import RunPanel from "../build/RunPanel";
import type { GraphDiagnostic } from "../diagnostics/diagnostics.types";
import ErrorsPanel from "../diagnostics/ErrorsPanel";
import SerialMonitorPanel from "../serial-monitor/SerialMonitorPanel";
import { useOutputStore } from "./output.store";

export default function OutputPanel({
	onSelectDiagnostic,
}: {
	onSelectDiagnostic: (diagnostic: GraphDiagnostic) => void;
}) {
	const activeTool = useOutputStore((state) => state.activeTool);
	return (
		<PanelContainer
			hasGap={false}
			hasPadding={false}
			className="min-h-0 min-w-0 overflow-hidden"
		>
			{activeTool === "run" && <RunPanel />}
			{activeTool === "serial-monitor" && <SerialMonitorPanel />}
			{activeTool === "errors" && <ErrorsPanel onSelect={onSelectDiagnostic} />}
		</PanelContainer>
	);
}
