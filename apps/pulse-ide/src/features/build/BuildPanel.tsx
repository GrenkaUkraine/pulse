import { StopIcon } from "@heroicons/react/16/solid";
import { Badge, Spinner, Text } from "@radix-ui/themes";
import { isTaskRunning } from "../../shared/types/task.types";
import { ToolbarButton } from "../../shared/ui/ToolbarButton";
import BuildOutput from "./BuildOutput";
import { useBuildStore } from "./build.store";

const emptyLogs: string[] = [];

export default function BuildPanel() {
	const kind = useBuildStore((state) => state.kind);
	const taskLabel = kind === "upload" ? "Upload" : "Build";
	const snapshot = useBuildStore((state) => state.snapshot);
	const starting = useBuildStore((state) => state.starting);
	const error = useBuildStore((state) => state.error);
	const cancel = useBuildStore((state) => state.cancel);
	const running = starting || isTaskRunning(snapshot);
	const status = error
		? "Failed"
		: running
			? snapshot?.status === "cancelling"
				? "Cancelling"
				: "Running"
			: snapshot?.status === "ready"
				? "Succeeded"
				: snapshot?.status === "failed"
					? "Failed"
					: snapshot?.status === "cancelled"
						? "Cancelled"
						: "Idle";
	return (
		<>
			<div className="flex min-w-0 shrink-0 items-center gap-ui-3 border-b border-ui-border px-ui-3 py-ui-2">
				<Text size="2" weight="medium">
					{taskLabel}
				</Text>
				{running && <Spinner size="1" className="shrink-0" />}
				<Badge
					color={
						status === "Succeeded"
							? "green"
							: status === "Failed"
								? "red"
								: "gray"
					}
					variant="soft"
				>
					{status}
				</Badge>
				<Text
					size="1"
					color="gray"
					className="min-w-0 flex-1 truncate"
					title={error ?? snapshot?.message}
				>
					{snapshot
						? [snapshot.projectName, snapshot.uploadPort, snapshot.stage]
								.filter(Boolean)
								.join(" · ")
						: (error ?? "")}
				</Text>
				{running && (
					<ToolbarButton
						icon={StopIcon}
						size="1"
						aria-label={`Cancel ${taskLabel.toLowerCase()}`}
						title={`Cancel ${taskLabel.toLowerCase()}`}
						onClick={() => void cancel()}
						disabled={starting || !snapshot || snapshot.status === "cancelling"}
					/>
				)}
			</div>
			<BuildOutput
				runId={snapshot?.runId}
				logs={snapshot?.logs ?? emptyLogs}
				error={error}
			/>
		</>
	);
}
