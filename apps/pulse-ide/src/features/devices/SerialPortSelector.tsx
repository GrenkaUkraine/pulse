import {
	ArrowPathIcon,
	ChevronDownIcon,
	CpuChipIcon,
} from "@heroicons/react/16/solid";
import { DropdownMenu } from "@radix-ui/themes";
import { cn } from "../../shared/lib/cn";
import { isTaskRunning } from "../../shared/types/task.types";
import { useBuildStore } from "../build/build.store";
import { useDeviceStore } from "./device.store";

export default function SerialPortSelector() {
	const ports = useDeviceStore((state) => state.ports);
	const selectedPort = useDeviceStore((state) => state.selectedPort);
	const status = useDeviceStore((state) => state.status);
	const refreshing = useDeviceStore((state) => state.refreshing);
	const error = useDeviceStore((state) => state.error);
	const selectPort = useDeviceStore((state) => state.selectPort);
	const refresh = useDeviceStore((state) => state.refresh);
	const uploading = useBuildStore(
		(state) =>
			(state.starting && state.kind === "upload") ||
			(state.snapshot?.kind === "upload" && isTaskRunning(state.snapshot)),
	);
	const selected = ports.find((port) => port.name === selectedPort);
	const label = selected
		? `${selected.name} · ${selected.description}`
		: selectedPort
			? `${selectedPort} · ${status === "loading" ? "Scanning..." : "Disconnected"}`
			: "Select port";
	return (
		<DropdownMenu.Root
			onOpenChange={(open) => {
				if (open) void refresh();
			}}
		>
			<DropdownMenu.Trigger disabled={uploading}>
				<button
					type="button"
					aria-label="Upload port"
					title={label}
					className="flex h-8 min-w-0 max-w-44 items-center gap-ui-2 rounded-ui-2 px-ui-2 text-xs text-ui-muted outline-none hover:bg-ui-gray-4 hover:text-ui-foreground focus-visible:ring-2 focus-visible:ring-ui-accent disabled:opacity-50"
				>
					<CpuChipIcon aria-hidden="true" className="size-4 shrink-0" />
					<span className="min-w-0 truncate">{label}</span>
					<ChevronDownIcon aria-hidden="true" className="size-3 shrink-0" />
				</button>
			</DropdownMenu.Trigger>
			<DropdownMenu.Content
				size="1"
				align="end"
				className="max-h-80 max-w-88 overflow-y-auto"
			>
				<DropdownMenu.Label>Upload port</DropdownMenu.Label>
				<DropdownMenu.RadioGroup
					value={selectedPort ?? ""}
					onValueChange={(port) => {
						if (!uploading) selectPort(port);
					}}
				>
					{ports.map((port) => (
						<DropdownMenu.RadioItem
							key={port.name}
							value={port.name}
							disabled={uploading}
							title={[port.description, port.serialNumber]
								.filter(Boolean)
								.join(" · ")}
						>
							<span className="flex min-w-0 items-center gap-ui-2">
								<span className="shrink-0 font-medium">{port.name}</span>
								<span className="truncate opacity-70">{port.description}</span>
							</span>
						</DropdownMenu.RadioItem>
					))}
					{selectedPort && !selected && status !== "loading" && (
						<DropdownMenu.RadioItem value={selectedPort} disabled>
							{selectedPort} · Disconnected
						</DropdownMenu.RadioItem>
					)}
				</DropdownMenu.RadioGroup>
				{ports.length === 0 && (
					<DropdownMenu.Item disabled title={error ?? undefined}>
						{status === "loading"
							? "Scanning ports..."
							: error
								? "Cannot load serial ports"
								: "No serial ports connected"}
					</DropdownMenu.Item>
				)}
				<DropdownMenu.Separator />
				<DropdownMenu.Item
					disabled={refreshing}
					onSelect={(event) => {
						event.preventDefault();
						void refresh();
					}}
				>
					<ArrowPathIcon
						aria-hidden="true"
						className={cn("size-3.5", refreshing && "animate-spin")}
					/>
					Refresh ports
				</DropdownMenu.Item>
				{selectedPort && (
					<DropdownMenu.Item
						disabled={uploading}
						onSelect={() => selectPort(null)}
					>
						Clear selection
					</DropdownMenu.Item>
				)}
			</DropdownMenu.Content>
		</DropdownMenu.Root>
	);
}
