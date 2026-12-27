import { invoke } from "@tauri-apps/api/core";
import type { SerialPortInfo } from "./device.types";

export function listSerialPorts(): Promise<SerialPortInfo[]> {
	return invoke("list_serial_ports");
}
