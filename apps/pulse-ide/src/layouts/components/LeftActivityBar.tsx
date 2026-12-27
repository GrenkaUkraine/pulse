import {
	CommandLineIcon,
	ExclamationCircleIcon,
	WalletIcon,
	WrenchScrewdriverIcon,
} from "@heroicons/react/24/outline";
import {
	CommandLineIcon as CommandLineIconFilled,
	ExclamationCircleIcon as ExclamationCircleIconFilled,
	WalletIcon as WalletIconFilled,
	WrenchScrewdriverIcon as WrenchScrewdriverIconFilled,
} from "@heroicons/react/24/solid";
import { ToolbarButton } from "../../shared/ui/ToolbarButton.tsx";
import { ToolbarGroup } from "../../shared/ui/ToolbarGroup.tsx";

interface LeftActivityBarProps {
	nodesOpen: boolean;
	outputOpen: boolean;
	serialMonitorOpen: boolean;
	errorsOpen: boolean;
	onToggleErrors: () => void;
	onToggleSerialMonitor: () => void;
	onToggleNodes: () => void;
	onToggleOutput: () => void;
}

export default function LeftActivityBar({
	nodesOpen,
	outputOpen,
	serialMonitorOpen,
	errorsOpen,
	onToggleErrors,
	onToggleSerialMonitor,
	onToggleNodes,
	onToggleOutput,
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
					icon={WrenchScrewdriverIcon}
					activeIcon={WrenchScrewdriverIconFilled}
					aria-label="Output"
					active={outputOpen}
					onClick={onToggleOutput}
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
