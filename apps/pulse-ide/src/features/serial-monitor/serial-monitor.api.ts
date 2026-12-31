import { invoke } from "@tauri-apps/api/core";
import { subscribeChannel } from "../../shared/lib/subscribe-channel";
import type { LineEnding, SerialMonitorSnapshot } from "./serial-monitor.types";

export function watchSerialMonitor(
	onUpdate: (snapshot: SerialMonitorSnapshot) => void,
) {
	return subscribeChannel<SerialMonitorSnapshot, SerialMonitorSnapshot>(
		(channel) => invoke("get_serial_monitor_state", { onUpdate: channel }),
		(channelId) => invoke("unwatch_serial_monitor", { channelId }),
		onUpdate,
	);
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
