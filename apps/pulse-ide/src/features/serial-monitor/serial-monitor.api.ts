import { invoke } from "@tauri-apps/api/core";
import type { SerialMonitorSnapshot } from "./serial-monitor.types";

export function getSerialMonitorState(): Promise<SerialMonitorSnapshot> {
	return invoke("get_serial_monitor_state");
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
