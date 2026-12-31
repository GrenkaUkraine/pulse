import {
	ArrowLeftIcon,
	ArrowRightIcon,
	ArrowUpTrayIcon,
	Bars4Icon,
	Cog6ToothIcon,
	CubeIcon,
} from "@heroicons/react/24/outline";
import { HeartIcon } from "@heroicons/react/24/solid";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useRef, useState } from "react";
import { runApplicationCommand } from "../../app/application.commands";
import { useShortcutStore } from "../../app/shortcuts/shortcut.store";
import { getShortcutLabel } from "../../app/shortcuts/shortcut.utils";
import LogoPulse from "../../assets/LogoPulse.svg?react";
import { useBuildStore } from "../../features/build/build.store";
import { useDeviceStore } from "../../features/devices/device.store";
import SerialPortSelector from "../../features/devices/SerialPortSelector";
import { useGraphStore } from "../../features/graph-editor/graph.store";
import { isTaskRunning } from "../../shared/types/task.types";
import { ToolbarButton } from "../../shared/ui/ToolbarButton";
import { ToolbarGroup } from "../../shared/ui/ToolbarGroup";
import ApplicationMenu from "./ApplicationMenu/ApplicationMenu";
import WindowControls from "./WindowControls.tsx";

export default function TitleBar() {
	const appWindow = getCurrentWindow();
	const [menuOpen, setMenuOpen] = useState(false);
	const menuButton = useRef<HTMLButtonElement>(null);
	function closeMenu(restoreFocus = false) {
		setMenuOpen(false);
		if (restoreFocus)
			requestAnimationFrame(() =>
				menuButton.current?.focus({ preventScroll: true }),
			);
	}
	function selectMenuItem(id: string, action?: () => unknown) {
		closeMenu(
			id !== "new-project" &&
				id !== "open-project" &&
				id !== "save-project-as" &&
				!id.startsWith("recent:"),
		);
		if (action) void Promise.resolve().then(action).catch(console.error);
		else runApplicationCommand(id);
	}
	const bindings = useShortcutStore((state) => state.bindings);
	const undoShortcut = getShortcutLabel(bindings.undo);
	const redoShortcut = getShortcutLabel(bindings.redo);
	const buildShortcut = getShortcutLabel(bindings["build-project"]);
	const uploadShortcut = getShortcutLabel(bindings.upload);
	const portConnected = useDeviceStore(
		(state) =>
			state.status === "ready" &&
			state.ports.some((port) => port.name === state.selectedPort),
	);
	const buildRunning = useBuildStore(
		(state) => state.starting || isTaskRunning(state.snapshot),
	);
	const canBuild = useGraphStore(
		(state) =>
			Boolean(state.projectPath) &&
			state.status === "ready" &&
			!state.openingProject,
	);
	const projectName = useGraphStore((state) => state.project?.name);
	const dirty = useGraphStore(
		(state) =>
			state.dirty ||
			state.pending > 0 ||
			state.nodes.some((node) => node.dragging),
	);
	const canUndo = useGraphStore((state) => state.canUndo);
	const canRedo = useGraphStore((state) => state.canRedo);
	const mutate = useGraphStore((state) => state.mutate);

	return (
		<div className="flex h-12 shrink-0 items-center">
			{menuOpen ? (
				<ApplicationMenu onClose={closeMenu} onSelect={selectMenuItem} />
			) : (
				<ToolbarGroup>
					<LogoPulse
						role="img"
						aria-label="Pulse IDE"
						className="size-8 shrink-0"
					/>
					<ToolbarButton
						ref={menuButton}
						icon={Bars4Icon}
						aria-label="Menu"
						aria-haspopup="menu"
						onClick={() => setMenuOpen(true)}
					/>
					<ToolbarButton
						icon={ArrowLeftIcon}
						aria-label="Undo"
						title={undoShortcut ? `Undo (${undoShortcut})` : "Undo"}
						disabled={!canUndo}
						onClick={() => void mutate({ type: "undo" })}
					/>
					<ToolbarButton
						icon={ArrowRightIcon}
						aria-label="Redo"
						title={redoShortcut ? `Redo (${redoShortcut})` : "Redo"}
						disabled={!canRedo}
						onClick={() => void mutate({ type: "redo" })}
					/>
				</ToolbarGroup>
			)}

			<div
				data-tauri-drag-region
				className="flex min-w-0 flex-1 items-center justify-center self-stretch px-ui-2"
			>
				<span className="pointer-events-none truncate text-xs text-ui-muted">
					{projectName}
					{dirty ? " *" : ""}
				</span>
			</div>

			<div className="flex shrink-0">
				{!menuOpen && (
					<>
						<ToolbarGroup>
							<SerialPortSelector />
							<ToolbarButton
								icon={CubeIcon}
								aria-label="Build"
								title={buildShortcut ? `Build (${buildShortcut})` : "Build"}
								disabled={!canBuild || buildRunning}
								onClick={() => runApplicationCommand("build-project")}
							/>
							<ToolbarButton
								icon={ArrowUpTrayIcon}
								aria-label="Upload"
								title={
									portConnected
										? uploadShortcut
											? `Upload (${uploadShortcut})`
											: "Upload"
										: "Select a connected upload port"
								}
								disabled={!canBuild || buildRunning || !portConnected}
								onClick={() => runApplicationCommand("upload")}
								variant="classic"
								color="crimson"
							/>
						</ToolbarGroup>
						<div data-tauri-drag-region className="w-6 self-stretch" />
						<ToolbarGroup>
							<ToolbarButton icon={Cog6ToothIcon} aria-label="Settings" />
							<ToolbarButton
								icon={HeartIcon}
								aria-label="Donate"
								variant="soft"
								color="crimson"
							/>
						</ToolbarGroup>
					</>
				)}
				<div>
					<WindowControls
						onMinimize={() => void appWindow.minimize().catch(console.error)}
						onToggleMaximize={() =>
							void appWindow.toggleMaximize().catch(console.error)
						}
						onClose={() => void appWindow.close().catch(console.error)}
					/>
				</div>
			</div>
		</div>
	);
}
