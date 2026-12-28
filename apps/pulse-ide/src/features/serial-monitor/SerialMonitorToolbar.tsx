import { PlayIcon, StopIcon, TrashIcon } from "@heroicons/react/16/solid";
import { Badge, Text } from "@radix-ui/themes";
import { isTaskRunning } from "../../shared/types/task.types";
import { ToolbarButton } from "../../shared/ui/ToolbarButton";
import { useBuildStore } from "../build/build.store";
import { useDeviceStore } from "../devices/device.store";
import { useGraphStore } from "../graph-editor/graph.store";
import { useSerialMonitorStore } from "./serial-monitor.store";

export default function SerialMonitorToolbar() {
	const selectedPort = useDeviceStore((state) => state.selectedPort);
	const portAvailable = useDeviceStore(
		(state) =>
			state.status === "ready" &&
			state.ports.some((port) => port.name === state.selectedPort),
	);
	const ready = useGraphStore(
		(state) =>
			state.status === "ready" &&
			!state.openingProject &&
			Boolean(state.projectPath),
	);
	const projectBaudRate = useGraphStore(
		(state) =>
			state.project?.serialBaudRate ?? state.project?.defaultSerialBaudRate,
	);
	const uploading = useBuildStore(
		(state) =>
			(state.starting && state.kind === "upload") ||
			(state.snapshot?.kind === "upload" && isTaskRunning(state.snapshot)),
	);
	const status = useSerialMonitorStore(
		(state) => state.snapshot?.status ?? "disconnected",
	);
	const monitorPort = useSerialMonitorStore((state) => state.snapshot?.port);
	const monitorBaudRate = useSerialMonitorStore(
		(state) => state.snapshot?.baudRate,
	);
	const hasOutput = useSerialMonitorStore((state) =>
		Boolean(state.snapshot?.text),
	);
	const busy = useSerialMonitorStore((state) => state.busy);
	const connect = useSerialMonitorStore((state) => state.connect);
	const disconnect = useSerialMonitorStore((state) => state.disconnect);
	const clear = useSerialMonitorStore((state) => state.clear);
	const active = status !== "disconnected";
	const port = active ? monitorPort : selectedPort;
	const baudRate = active ? monitorBaudRate : projectBaudRate;
	return (
		<>
			<div className="flex min-w-0 shrink-0 flex-wrap items-center gap-ui-3 px-ui-3 h-12">
				<Text size="2" weight="bold">
					Serial Monitor
				</Text>
				<Badge color={status === "connected" ? "green" : "gray"} variant="soft">
					{status === "connected"
						? "Connected"
						: status === "connecting"
							? "Connecting"
							: "Disconnected"}
				</Badge>
				<Text size="1" color="gray" className="min-w-0 flex-1 truncate">
					{port
						? `${port}${active || portAvailable ? "" : " · Unavailable"}`
						: "No port selected"}
					{baudRate ? ` · ${baudRate} baud` : ""}
				</Text>
			</div>
			<div className="flex shrink-0 items-center gap-ui-2 px-ui-3 pb-ui-1">
				<ToolbarButton
					icon={active ? StopIcon : PlayIcon}
					size="1"
					aria-label={
						active ? "Disconnect serial monitor" : "Connect serial monitor"
					}
					title={active ? "Disconnect" : "Connect"}
					disabled={
						busy || (!active && (!ready || !portAvailable || uploading))
					}
					onClick={() => void (active ? disconnect() : connect())}
				/>
				<ToolbarButton
					icon={TrashIcon}
					size="1"
					aria-label="Clear serial output"
					title="Clear output"
					disabled={!hasOutput}
					onClick={() => void clear()}
				/>
			</div>
		</>
	);
}
