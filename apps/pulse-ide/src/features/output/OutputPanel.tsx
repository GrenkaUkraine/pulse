import PanelContainer from "../../shared/ui/PanelContainer.tsx";
import RunPanel from "../build/RunPanel";
import ErrorsPanel from "../diagnostics/ErrorsPanel";
import SerialMonitorPanel from "../serial-monitor/SerialMonitorPanel";
import { useOutputStore } from "./output.store";

export default function OutputPanel() {
	const activeTool = useOutputStore((state) => state.activeTool);
	return (
		<PanelContainer
			hasGap={false}
			hasPadding={false}
			className="min-h-0 min-w-0 overflow-hidden"
		>
			{activeTool === "run" && <RunPanel />}
			{activeTool === "serial-monitor" && <SerialMonitorPanel />}
			{activeTool === "errors" && <ErrorsPanel />}
		</PanelContainer>
	);
}
