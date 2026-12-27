import { create } from "zustand";
import { useDeviceStore } from "../devices/device.store";
import {
	useGraphStore,
	waitForGraphActions,
} from "../graph-editor/graph.store";
import {
	clearSerialMonitor,
	startSerialMonitor,
	stopSerialMonitor,
} from "./serial-monitor.api";
import type { SerialMonitorSnapshot } from "./serial-monitor.types";

export const baudRates = [
	300, 1200, 2400, 4800, 9600, 19200, 38400, 57600, 115200, 230400,
];

interface SerialMonitorState {
	snapshot: SerialMonitorSnapshot | null;
	busy: boolean;
	accept: (snapshot: SerialMonitorSnapshot) => void;
	connect: () => Promise<void>;
	disconnect: () => Promise<void>;
	clear: () => Promise<void>;
}

export const useSerialMonitorStore = create<SerialMonitorState>((set, get) => ({
	snapshot: null,
	busy: false,
	accept(snapshot) {
		const current = get().snapshot;
		if (current && current.sequence >= snapshot.sequence) return;
		if (snapshot.error && snapshot.error !== current?.error)
			console.error("Serial monitor:", snapshot.error);
		set({ snapshot });
	},
	async connect() {
		if (get().busy) return;
		set({ busy: true });
		try {
			await waitForGraphActions();
			const graph = useGraphStore.getState();
			const port = useDeviceStore.getState().selectedPort;
			if (
				graph.status !== "ready" ||
				graph.openingProject ||
				!graph.graphId ||
				!graph.projectPath
			)
				throw new Error(
					"Create or open a project before connecting the serial monitor",
				);
			if (!port) throw new Error("Select a serial port first");
			await useDeviceStore.getState().refresh();
			const devices = useDeviceStore.getState();
			if (
				devices.status !== "ready" ||
				!devices.ports.some((item) => item.name === port)
			)
				throw new Error("Select an available serial port");
			if (
				useGraphStore.getState().graphId !== graph.graphId ||
				useGraphStore.getState().openingProject
			)
				throw new Error("The active project has changed");
			get().accept(await startSerialMonitor(graph.graphId, port));
		} catch (error) {
			console.error("Failed to connect serial monitor:", error);
		} finally {
			set({ busy: false });
		}
	},
	async disconnect() {
		const sessionId = get().snapshot?.sessionId;
		if (!sessionId || get().busy) return;
		set({ busy: true });
		try {
			get().accept(await stopSerialMonitor(sessionId));
		} catch (error) {
			console.error("Failed to disconnect serial monitor:", error);
		} finally {
			set({ busy: false });
		}
	},
	async clear() {
		try {
			get().accept(await clearSerialMonitor());
		} catch (error) {
			console.error("Failed to clear serial output:", error);
		}
	},
}));
