import { ExclamationCircleIcon } from "@heroicons/react/16/solid";
import { Badge } from "@radix-ui/themes";
import { useGraphStore } from "../../features/graph-editor/graph.store";
import { useOutputStore } from "../../features/output/output.store";

export default function StatusBar() {
	const errorCount = useGraphStore((state) => state.diagnostics.length);
	const show = useOutputStore((state) => state.show);
	return (
		<div className="flex w-full justify-between p-ui-2">
			<Badge variant="outline" color={errorCount ? "red" : "gray"}>
				{errorCount ? "Errors" : "Ready"}
			</Badge>
			<Badge asChild variant="soft" color="red">
				<button
					type="button"
					aria-label={`Show errors (${errorCount})`}
					title="Open Errors"
					onClick={() => show("errors")}
					className="cursor-pointer"
				>
					<ExclamationCircleIcon aria-hidden="true" className="size-3" />
					{errorCount}
				</button>
			</Badge>
		</div>
	);
}
