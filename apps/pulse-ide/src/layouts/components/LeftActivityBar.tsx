import {
	CommandLineIcon,
	WalletIcon,
	WrenchScrewdriverIcon,
} from "@heroicons/react/24/outline";
import {
	CommandLineIcon as CommandLineIconFilled,
	WalletIcon as WalletIconFilled,
	WrenchScrewdriverIcon as WrenchScrewdriverIconFilled,
} from "@heroicons/react/24/solid";
import { ToolbarButton } from "../../shared/ui/ToolbarButton.tsx";
import { ToolbarGroup } from "../../shared/ui/ToolbarGroup.tsx";

interface LeftActivityBarProps {
	nodesOpen: boolean;
	outputOpen: boolean;
	serialMonitorOpen: boolean;
	onToggleSerialMonitor: () => void;
	onToggleNodes: () => void;
	onToggleOutput: () => void;
}

export default function LeftActivityBar({
	nodesOpen,
	outputOpen,
	serialMonitorOpen,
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
			</ToolbarGroup>
		</div>
	);
}
