import { Channel, invoke } from "@tauri-apps/api/core";
import type { LineEnding, SerialMonitorSnapshot } from "./serial-monitor.types";

export function getSerialMonitorState(
	onUpdate: (snapshot: SerialMonitorSnapshot) => void,
): Promise<SerialMonitorSnapshot> {
	const onUpdateChannel = new Channel<SerialMonitorSnapshot>();
	onUpdateChannel.onmessage = onUpdate;
	return invoke("get_serial_monitor_state", { onUpdate: onUpdateChannel });
}

export function startSerialMonitor(
	graphId: string,
	port: string,
): Promise<SerialMonitorSnapshot> {
	return invoke("start_serial_monitor", { graphId, port });
}

export function stopSerialMonitor(
	sessionId: string,
): Promise<SerialMonitorSnapshot> {
	return invoke("stop_serial_monitor", { sessionId });
}

export function clearSerialMonitor(): Promise<SerialMonitorSnapshot> {
	return invoke("clear_serial_monitor");
}

export function sendSerialMessage(
	sessionId: string,
	message: string,
	lineEnding: LineEnding,
): Promise<void> {
	return invoke("send_serial_message", { sessionId, message, lineEnding });
}
