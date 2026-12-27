import { Button, Heading, Spinner, Text } from "@radix-ui/themes";
import { getCurrentWindow } from "@tauri-apps/api/window";
import PreparationLog from "./PreparationLog";
import { usePreparation } from "./usePreparation";

const emptyLogs: string[] = [];

export default function PreparationWindow() {
	const { snapshot, error, retrying, retry, cancel } = usePreparation();
	const running =
		!error &&
		(!snapshot ||
			snapshot.status === "running" ||
			snapshot.status === "cancelling" ||
			retrying);
	const title =
		error || snapshot?.status === "failed"
			? "Preparation failed"
			: snapshot?.status === "cancelled"
				? "Cancelled"
				: snapshot?.status === "ready"
					? "Ready"
					: (snapshot?.stage ?? "Starting");
	const canRetry = Boolean(
		error || snapshot?.status === "failed" || snapshot?.status === "cancelled",
	);
	function close() {
		void getCurrentWindow().close().catch(console.error);
	}
	return (
		<main className="flex h-screen flex-col overflow-hidden bg-ui-panel text-ui-foreground">
			<div className="flex min-h-0 min-w-0 flex-1 flex-col gap-ui-4 overflow-hidden p-ui-4">
				<div className="flex min-w-0 shrink-0 flex-col gap-ui-2">
					<Heading size="4">Preparing project</Heading>
					<Text
						size="2"
						color="gray"
						className="truncate"
						title={snapshot?.projectName}
					>
						{snapshot?.projectName ?? "Setting up your development environment"}
					</Text>
				</div>
				<div className="flex min-w-0 shrink-0 items-start gap-ui-3">
					{running && <Spinner size="3" className="shrink-0" />}
					<div className="flex min-w-0 flex-col gap-ui-2">
						<Text size="2" weight="medium">
							{title}
						</Text>
						<Text
							size="2"
							color="gray"
							className="line-clamp-3 break-words [overflow-wrap:anywhere]"
						>
							{error ??
								snapshot?.message ??
								"Connecting to the preparation task..."}
						</Text>
					</div>
				</div>
				<PreparationLog logs={snapshot?.logs ?? emptyLogs} />
			</div>
			<div className="flex shrink-0 justify-end gap-ui-3 border-t border-ui-border px-ui-4 py-ui-4">
				{canRetry && (
					<Button
						type="button"
						variant="soft"
						onClick={() => void retry()}
						disabled={retrying}
					>
						Retry
					</Button>
				)}
				{running ? (
					<Button
						type="button"
						variant="soft"
						color="gray"
						onClick={() => void cancel()}
						disabled={!snapshot || snapshot.status === "cancelling" || retrying}
					>
						Cancel
					</Button>
				) : (
					<Button type="button" onClick={close}>
						{snapshot?.status === "ready" ? "Done" : "Close"}
					</Button>
				)}
			</div>
		</main>
	);
}
