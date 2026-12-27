import { Badge, Tabs } from "@radix-ui/themes";
import PanelContainer from "../../shared/ui/PanelContainer.tsx";
import BuildPanel from "../build/BuildPanel";
import { useBuildStore } from "../build/build.store";
import ErrorsPanel from "../diagnostics/ErrorsPanel";
import { useGraphStore } from "../graph-editor/graph.store";
import SerialMonitorPanel from "../serial-monitor/SerialMonitorPanel";
import { type OutputTab, useOutputStore } from "./output.store";

export default function OutputPanel() {
	const activeTab = useOutputStore((state) => state.activeTab);
	const show = useOutputStore((state) => state.show);
	const errorCount = useGraphStore((state) => state.diagnostics.length);
	const kind = useBuildStore((state) => state.kind);
	return (
		<PanelContainer
			hasGap={false}
			hasPadding={false}
			className="min-h-0 min-w-0 overflow-hidden"
		>
			<Tabs.Root
				value={activeTab}
				onValueChange={(tab) => show(tab as OutputTab)}
				className="flex min-h-0 flex-1 flex-col"
			>
				<Tabs.List size="1" className="shrink-0">
					<Tabs.Trigger value="build">
						{kind === "upload" ? "Upload" : "Build"}
					</Tabs.Trigger>
					<Tabs.Trigger value="serial-monitor">Serial Monitor</Tabs.Trigger>
					<Tabs.Trigger value="errors">
						Errors{" "}
						<Badge color="red" variant="soft">
							{errorCount}
						</Badge>
					</Tabs.Trigger>
				</Tabs.List>
				<Tabs.Content
					value="build"
					className="min-h-0 flex-1 flex-col data-[state=active]:flex"
				>
					<BuildPanel />
				</Tabs.Content>
				<Tabs.Content
					value="serial-monitor"
					className="min-h-0 flex-1 flex-col data-[state=active]:flex"
				>
					<SerialMonitorPanel />
				</Tabs.Content>
				<Tabs.Content
					value="errors"
					className="min-h-0 flex-1 flex-col data-[state=active]:flex"
				>
					<ErrorsPanel />
				</Tabs.Content>
			</Tabs.Root>
		</PanelContainer>
	);
}
