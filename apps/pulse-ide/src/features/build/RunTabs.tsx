import { Tabs } from "radix-ui";

export default function RunTabs() {
	return (
		<Tabs.List aria-label="Run output" className="flex items-center gap-ui-1">
			{(["build", "upload"] as const).map((kind) => (
				<Tabs.Trigger
					key={kind}
					value={kind}
					className="rounded-ui-2 border border-transparent px-ui-3 py-ui-1 text-sm text-ui-muted outline-none hover:text-ui-foreground focus-visible:ring-2 focus-visible:ring-ui-accent data-[state=active]:border-ui-border data-[state=active]:bg-ui-gray-3 data-[state=active]:text-ui-foreground"
				>
					{kind === "build" ? "Build" : "Upload"}
				</Tabs.Trigger>
			))}
		</Tabs.List>
	);
}
