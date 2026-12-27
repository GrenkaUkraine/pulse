import { Button, Select, TextField } from "@radix-ui/themes";
import { isTaskRunning } from "../../shared/types/task.types";
import { useBuildStore } from "../build/build.store";
import { useDeviceStore } from "../devices/device.store";
import { useGraphStore } from "../graph-editor/graph.store";
import { useSerialMonitorStore } from "./serial-monitor.store";
import type { LineEnding } from "./serial-monitor.types";

export default function SerialMonitorInput() {
	const message = useSerialMonitorStore((state) => state.message);
	const lineEnding = useSerialMonitorStore((state) => state.lineEnding);
	const setMessage = useSerialMonitorStore((state) => state.setMessage);
	const setLineEnding = useSerialMonitorStore((state) => state.setLineEnding);
	const send = useSerialMonitorStore((state) => state.send);
	const sending = useSerialMonitorStore((state) => state.sending);
	const busy = useSerialMonitorStore((state) => state.busy);
	const connected = useSerialMonitorStore(
		(state) => state.snapshot?.status === "connected",
	);
	const monitorPort = useSerialMonitorStore((state) => state.snapshot?.port);
	const monitorGraphId = useSerialMonitorStore(
		(state) => state.snapshot?.graphId,
	);
	const selectedPort = useDeviceStore((state) => state.selectedPort);
	const graphId = useGraphStore((state) => state.graphId);
	const ready = useGraphStore(
		(state) => state.status === "ready" && !state.openingProject,
	);
	const uploading = useBuildStore(
		(state) =>
			state.kind === "upload" &&
			(state.starting || isTaskRunning(state.snapshot)),
	);
	const canSend =
		connected &&
		ready &&
		monitorGraphId === graphId &&
		monitorPort === selectedPort &&
		!busy &&
		!sending &&
		!uploading &&
		Boolean(message || lineEnding !== "none");
	return (
		<form
			className="flex shrink-0 flex-wrap items-center gap-ui-2 border-t border-ui-border p-ui-2"
			onSubmit={(event) => {
				event.preventDefault();
				if (canSend) void send();
			}}
		>
			<TextField.Root
				size="1"
				className="min-w-24 flex-1"
				aria-label="Serial message"
				placeholder="Send a message..."
				autoComplete="off"
				spellCheck={false}
				maxLength={1024}
				value={message}
				onChange={(event) => setMessage(event.target.value)}
				onKeyDown={(event) => {
					if (
						event.key === "Enter" &&
						(event.repeat || event.nativeEvent.isComposing)
					)
						event.preventDefault();
				}}
			/>
			<Select.Root
				size="1"
				value={lineEnding}
				onValueChange={(value) => setLineEnding(value as LineEnding)}
			>
				<Select.Trigger aria-label="Serial line ending" />
				<Select.Content>
					<Select.Item value="none">No line ending</Select.Item>
					<Select.Item value="lf">Newline (LF)</Select.Item>
					<Select.Item value="cr">Carriage return (CR)</Select.Item>
					<Select.Item value="crlf">Both (CRLF)</Select.Item>
				</Select.Content>
			</Select.Root>
			<Button type="submit" size="1" disabled={!canSend} loading={sending}>
				Send
			</Button>
		</form>
	);
}
