import { ArrowPathIcon, StopIcon } from "@heroicons/react/24/outline";
import { Text } from "@radix-ui/themes";
import { isTaskRunning } from "../../shared/types/task.types";
import { ToolbarButton } from "../../shared/ui/ToolbarButton";
import { useDeviceStore } from "../devices/device.store";
import { useGraphStore } from "../graph-editor/graph.store";
import { useBuildStore } from "./build.store";

export default function RunToolbar() {
	const kind = useBuildStore((state) => state.selectedKind);
	const snapshot = useBuildStore((state) => state.results[kind].snapshot);
	const error = useBuildStore((state) => state.results[kind].error);
	const starting = useBuildStore(
		(state) => state.starting && state.kind === kind,
	);
	const busy = useBuildStore(
		(state) => state.starting || isTaskRunning(state.snapshot),
	);
	const cancellable = useBuildStore(
		(state) =>
			isTaskRunning(state.snapshot) && state.snapshot?.status !== "cancelling",
	);
	const start = useBuildStore((state) => state.start);
	const cancel = useBuildStore((state) => state.cancel);
	const ready = useGraphStore(
		(state) =>
			state.status === "ready" &&
			!state.openingProject &&
			Boolean(state.projectPath),
	);
	const portAvailable = useDeviceStore(
		(state) =>
			state.status === "ready" &&
			state.ports.some((port) => port.name === state.selectedPort),
	);
	const status = error
		? "Failed"
		: starting
			? "Starting..."
			: snapshot?.status === "running"
				? snapshot.message
				: snapshot?.status === "cancelling"
					? "Cancelling..."
					: snapshot?.status === "ready"
						? "Succeeded"
						: snapshot?.status === "failed"
							? "Failed"
							: snapshot?.status === "cancelled"
								? "Cancelled"
								: "";
	const label = kind === "build" ? "Build" : "Upload";
	return (
		<div className="flex min-w-0 shrink-0 items-center gap-ui-2 px-ui-3 pb-ui-1">
			<ToolbarButton
				icon={ArrowPathIcon}
				size="1"
				aria-label={`Rerun ${label.toLowerCase()}`}
				title={label}
				disabled={busy || !ready || (kind === "upload" && !portAvailable)}
				onClick={() => void start(kind)}
			/>
			<ToolbarButton
				icon={StopIcon}
				size="1"
				color="red"
				aria-label="Stop running task"
				title="Stop running task"
				disabled={!cancellable}
				onClick={() => void cancel()}
			/>
			<Text
				size="1"
				color="gray"
				role="status"
				className="min-w-0 truncate"
				title={error ?? snapshot?.message}
			>
				{status}
			</Text>
		</div>
	);
}
