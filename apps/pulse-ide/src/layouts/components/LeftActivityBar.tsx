import {
	CommandLineIcon,
	ExclamationCircleIcon,
	PlayIcon,
	WalletIcon,
} from "@heroicons/react/24/outline";
import {
	CommandLineIcon as CommandLineIconFilled,
	ExclamationCircleIcon as ExclamationCircleIconFilled,
	PlayIcon as PlayIconFilled,
	WalletIcon as WalletIconFilled,
} from "@heroicons/react/24/solid";
import { ToolbarButton } from "../../shared/ui/ToolbarButton.tsx";
import { ToolbarGroup } from "../../shared/ui/ToolbarGroup.tsx";

interface LeftActivityBarProps {
	nodesOpen: boolean;
	runOpen: boolean;
	serialMonitorOpen: boolean;
	errorsOpen: boolean;
	onToggleErrors: () => void;
	onToggleSerialMonitor: () => void;
	onToggleNodes: () => void;
	onToggleRun: () => void;
}

export default function LeftActivityBar({
	nodesOpen,
	runOpen,
	serialMonitorOpen,
	errorsOpen,
	onToggleErrors,
	onToggleSerialMonitor,
	onToggleNodes,
	onToggleRun,
}: LeftActivityBarProps) {
	return (
		<div className="flex flex-col justify-between">
			<ToolbarGroup direction="vertical" className="py-0">
				<ToolbarButton
					icon={WalletIcon}
					activeIcon={WalletIconFilled}
					aria-label="Nodes"
					active={nodesOpen}
					onClick={onToggleNodes}
				/>
			</ToolbarGroup>
			<ToolbarGroup direction="vertical" className="py-0">
				<ToolbarButton
					icon={PlayIcon}
					activeIcon={PlayIconFilled}
					aria-label="Run"
					title="Run"
					active={runOpen}
					onClick={onToggleRun}
				/>
				<ToolbarButton
					icon={CommandLineIcon}
					activeIcon={CommandLineIconFilled}
					aria-label="Serial Monitor"
					title="Serial Monitor"
					active={serialMonitorOpen}
					onClick={onToggleSerialMonitor}
				/>
				<ToolbarButton
					icon={ExclamationCircleIcon}
					activeIcon={ExclamationCircleIconFilled}
					aria-label="Errors"
					title="Errors"
					active={errorsOpen}
					onClick={onToggleErrors}
				/>
			</ToolbarGroup>
		</div>
	);
}
