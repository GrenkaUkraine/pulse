import {
	CommandLineIcon,
	ExclamationCircleIcon,
	FolderIcon,
	PlayIcon,
	VariableIcon,
	WalletIcon,
} from "@heroicons/react/24/outline";
import {
	CommandLineIcon as CommandLineIconFilled,
	ExclamationCircleIcon as ExclamationCircleIconFilled,
	FolderIcon as FolderIconFilled,
	PlayIcon as PlayIconFilled,
	VariableIcon as VariableIconFilled,
	WalletIcon as WalletIconFilled,
} from "@heroicons/react/24/solid";
import { ToolbarButton } from "../../shared/ui/ToolbarButton.tsx";
import { ToolbarGroup } from "../../shared/ui/ToolbarGroup.tsx";

interface LeftActivityBarProps {
	nodesOpen: boolean;
	variablesOpen: boolean;
	projectOpen: boolean;
	runOpen: boolean;
	serialMonitorOpen: boolean;
	errorsOpen: boolean;
	onToggleErrors: () => void;
	onToggleSerialMonitor: () => void;
	onToggleNodes: () => void;
	onToggleVariables: () => void;
	onToggleProject: () => void;
	onToggleRun: () => void;
}

export default function LeftActivityBar({
	nodesOpen,
	variablesOpen,
	projectOpen,
	runOpen,
	serialMonitorOpen,
	errorsOpen,
	onToggleErrors,
	onToggleSerialMonitor,
	onToggleNodes,
	onToggleVariables,
	onToggleProject,
	onToggleRun,
}: LeftActivityBarProps) {
	return (
		<div className="flex flex-col justify-between">
			<ToolbarGroup direction="vertical" className="py-0">
				<ToolbarButton
					icon={WalletIcon}
					activeIcon={WalletIconFilled}
					aria-label="Nodes"
					title="Nodes"
					active={nodesOpen}
					onClick={onToggleNodes}
				/>
				<ToolbarButton
					icon={VariableIcon}
					activeIcon={VariableIconFilled}
					aria-label="Variables"
					title="Variables"
					active={variablesOpen}
					onClick={onToggleVariables}
				/>
				<ToolbarButton
					icon={FolderIcon}
					activeIcon={FolderIconFilled}
					aria-label="Project"
					title="Project"
					active={projectOpen}
					onClick={onToggleProject}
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
