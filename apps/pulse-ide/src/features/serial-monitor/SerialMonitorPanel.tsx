import SerialMonitorInput from "./SerialMonitorInput";
import SerialMonitorOutput from "./SerialMonitorOutput";
import SerialMonitorToolbar from "./SerialMonitorToolbar";

export default function SerialMonitorPanel() {
	return (
		<>
			<SerialMonitorToolbar />
			<SerialMonitorOutput />
			<SerialMonitorInput />
		</>
	);
}
