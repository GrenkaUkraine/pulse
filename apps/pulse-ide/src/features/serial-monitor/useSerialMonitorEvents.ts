import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { useEffect } from "react";
import { useDeviceStore } from "../devices/device.store";
import { useGraphStore } from "../graph-editor/graph.store";
import { getSerialMonitorState } from "./serial-monitor.api";
import { useSerialMonitorStore } from "./serial-monitor.store";
import type { SerialMonitorSnapshot } from "./serial-monitor.types";

export function useSerialMonitorEvents() {
	useEffect(() => {
		let disposed = false;
		let unlisten: UnlistenFn | undefined;
		async function connect() {
			const stop = await listen<SerialMonitorSnapshot>(
				"serial-monitor-updated",
				(event) => {
					if (!disposed) useSerialMonitorStore.getState().accept(event.payload);
				},
			);
			if (disposed) {
				stop();
				return;
			}
			unlisten = stop;
			const snapshot = await getSerialMonitorState();
			if (!disposed) useSerialMonitorStore.getState().accept(snapshot);
		}
		void connect().catch(console.error);
		return () => {
			disposed = true;
			unlisten?.();
		};
	}, []);

	const sessionId = useSerialMonitorStore((state) => state.snapshot?.sessionId);
	const status = useSerialMonitorStore((state) => state.snapshot?.status);
	const port = useSerialMonitorStore((state) => state.snapshot?.port);
	const monitorGraphId = useSerialMonitorStore(
		(state) => state.snapshot?.graphId,
	);
	const monitorBaudRate = useSerialMonitorStore(
		(state) => state.snapshot?.baudRate,
	);
	const busy = useSerialMonitorStore((state) => state.busy);
	const selectedPort = useDeviceStore((state) => state.selectedPort);
	const portUnavailable = useDeviceStore(
		(state) =>
			state.status === "ready" &&
			Boolean(state.selectedPort) &&
			!state.ports.some((item) => item.name === state.selectedPort),
	);
	const graphId = useGraphStore((state) => state.graphId);
	const ready = useGraphStore((state) => state.status === "ready");
	const baudRate = useGraphStore(
		(state) =>
			state.project?.serialBaudRate ?? state.project?.defaultSerialBaudRate,
	);
	useEffect(() => {
		if (!sessionId || !status || status === "disconnected" || busy) return;
		if (
			port !== selectedPort ||
			portUnavailable ||
			(ready && (monitorGraphId !== graphId || monitorBaudRate !== baudRate))
		) {
			void useSerialMonitorStore.getState().disconnect();
		}
	}, [
		sessionId,
		status,
		port,
		selectedPort,
		portUnavailable,
		busy,
		ready,
		monitorGraphId,
		graphId,
		monitorBaudRate,
		baudRate,
	]);
}
