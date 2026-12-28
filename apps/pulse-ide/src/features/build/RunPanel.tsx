import { Text } from "@radix-ui/themes";
import { Tabs } from "radix-ui";
import BuildOutput from "./BuildOutput";
import { useBuildStore } from "./build.store";
import RunTabs from "./RunTabs";
import RunToolbar from "./RunToolbar";

const emptyLogs: string[] = [];

export default function RunPanel() {
	const selectedKind = useBuildStore((state) => state.selectedKind);
	const select = useBuildStore((state) => state.select);
	const results = useBuildStore((state) => state.results);
	return (
		<Tabs.Root
			value={selectedKind}
			onValueChange={(kind) => {
				if (kind === "build" || kind === "upload") select(kind);
			}}
			className="flex min-h-0 flex-1 flex-col"
		>
			<div className="flex shrink-0 items-center gap-ui-4 px-ui-3 h-12">
				<Text size="2" weight="bold">
					Run
				</Text>
				<RunTabs />
			</div>
			<RunToolbar />
			{(["build", "upload"] as const).map((kind) => (
				<Tabs.Content
					key={kind}
					value={kind}
					className="min-h-0 flex-1 flex-col outline-none focus-visible:ring-1 focus-visible:ring-inset focus-visible:ring-ui-accent data-[state=active]:flex"
				>
					<BuildOutput
						runId={results[kind].snapshot?.runId}
						logs={results[kind].snapshot?.logs ?? emptyLogs}
						error={results[kind].error}
					/>
				</Tabs.Content>
			))}
		</Tabs.Root>
	);
}
