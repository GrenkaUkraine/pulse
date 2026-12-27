import { create } from "zustand";
import { persist } from "zustand/middleware";
import { listSerialPorts } from "./device.api";
import type { SerialPortInfo } from "./device.types";

interface DeviceState {
	ports: SerialPortInfo[];
	selectedPort: string | null;
	status: "idle" | "loading" | "ready" | "error";
	refreshing: boolean;
	error: string | null;
	selectPort: (port: string | null) => void;
	refresh: () => Promise<void>;
}

let refreshing: Promise<void> | undefined;

export const useDeviceStore = create<DeviceState>()(
	persist(
		(set, get) => ({
			ports: [],
			selectedPort: null,
			status: "idle",
			refreshing: false,
			error: null,
			selectPort(selectedPort) {
				set({ selectedPort });
			},
			refresh() {
				if (refreshing) return refreshing;
				set({
					refreshing: true,
					status: get().status === "ready" ? "ready" : "loading",
					error: null,
				});
				const request = listSerialPorts()
					.then((ports) => {
						set({
							ports: ports
								.slice()
								.sort((a, b) =>
									a.name.localeCompare(b.name, undefined, { numeric: true }),
								),
							status: "ready",
						});
					})
					.catch((reason) => {
						console.error("Failed to list serial ports:", reason);
						set({ ports: [], status: "error", error: String(reason) });
					})
					.finally(() => {
						refreshing = undefined;
						set({ refreshing: false });
					});
				refreshing = request;
				return request;
			},
		}),
		{
			name: "pulse-ide.device-settings",
			version: 1,
			partialize: (state) => ({ selectedPort: state.selectedPort }),
			merge: (persisted, current) => {
				const selected = (persisted as { selectedPort?: unknown } | undefined)
					?.selectedPort;
				return {
					...current,
					selectedPort: typeof selected === "string" ? selected : null,
				};
			},
		},
	),
);
