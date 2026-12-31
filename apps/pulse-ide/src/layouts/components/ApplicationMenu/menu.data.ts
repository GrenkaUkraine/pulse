import { Cog6ToothIcon, FolderOpenIcon } from "@heroicons/react/24/outline";
import { openRecentProject } from "../../../features/project/project.actions";
import {
	type RecentProject,
	useRecentProjectsStore,
} from "../../../features/project/recent-projects.store";
import type { MenuDefinition, MenuEntry } from "./menu.types";

const applicationMenus: MenuDefinition[] = [
	{
		id: "file",
		label: "File",
		items: [
			{
				type: "submenu",
				id: "new",
				label: "New",
				items: [
					{
						type: "item",
						id: "new-project",
						label: "Project...",
						shortcut: "new-project",
					},
				],
			},
			{
				type: "item",
				id: "open-project",
				label: "Open Project...",
				shortcut: "open-project",
				icon: FolderOpenIcon,
			},
			{
				type: "submenu",
				id: "recent-projects",
				label: "Recent Projects",
				items: [
					{
						type: "item",
						id: "no-recent-projects",
						label: "No recent projects",
						disabled: true,
					},
				],
			},
			{
				type: "item",
				id: "close-project",
				label: "Close Project",
				shortcut: "close-project",
			},
			{ type: "separator", id: "file-save" },
			{
				type: "item",
				id: "save-project",
				label: "Save Project",
				shortcut: "save-project",
			},
			{
				type: "item",
				id: "save-project-as",
				label: "Save Project As…",
				shortcut: "save-project-as",
			},
			{ type: "separator", id: "file-settings" },
			{
				type: "item",
				id: "settings",
				label: "Settings...",
				icon: Cog6ToothIcon,
			},
			{ type: "separator", id: "file-exit" },
			{ type: "item", id: "exit", label: "Exit" },
		],
	},
	{
		id: "edit",
		label: "Edit",
		items: [
			{ type: "item", id: "undo", label: "Undo", shortcut: "undo" },
			{ type: "item", id: "redo", label: "Redo", shortcut: "redo" },
			{ type: "separator", id: "edit-clipboard" },
			{ type: "item", id: "cut", label: "Cut", shortcut: "cut" },
			{ type: "item", id: "copy", label: "Copy", shortcut: "copy" },
			{ type: "item", id: "paste", label: "Paste", shortcut: "paste" },
			{
				type: "item",
				id: "duplicate",
				label: "Duplicate",
				shortcut: "duplicate",
			},
			{ type: "item", id: "delete", label: "Delete", shortcut: "delete" },
			{ type: "separator", id: "edit-selection" },
			{
				type: "item",
				id: "select-all",
				label: "Select All",
				shortcut: "select-all",
			},
			{
				type: "item",
				id: "clear-selection",
				label: "Deselect All",
				shortcut: "clear-selection",
			},
		],
	},
	{
		id: "view",
		label: "View",
		items: [
			{
				type: "submenu",
				id: "tool-windows",
				label: "Tool Windows",
				items: [
					{ type: "item", id: "node-palette", label: "Node Palette" },
					{ type: "item", id: "inspector", label: "Inspector" },
					{ type: "item", id: "run", label: "Run" },
					{ type: "item", id: "errors", label: "Errors" },
					{ type: "item", id: "serial-monitor", label: "Serial Monitor" },
				],
			},
			{ type: "separator", id: "view-zoom" },
			{ type: "item", id: "zoom-in", label: "Zoom In" },
			{ type: "item", id: "zoom-out", label: "Zoom Out" },
			{ type: "item", id: "fit-graph", label: "Fit Graph" },
			{ type: "separator", id: "view-screen" },
			{
				type: "item",
				id: "full-screen",
				label: "Full Screen",
				shortcut: "full-screen",
			},
		],
	},
	{
		id: "navigate",
		label: "Navigate",
		items: [
			{ type: "item", id: "search-nodes", label: "Search Nodes..." },
			{ type: "item", id: "focus-graph", label: "Focus Graph" },
			{ type: "separator", id: "navigate-nodes" },
			{ type: "item", id: "next-node", label: "Next Node" },
			{ type: "item", id: "previous-node", label: "Previous Node" },
		],
	},
	{
		id: "build",
		label: "Build",
		items: [
			{
				type: "item",
				id: "build-project",
				label: "Build Project",
				shortcut: "build-project",
			},
			{
				type: "item",
				id: "upload",
				label: "Upload to Board",
				shortcut: "upload",
			},
			{ type: "separator", id: "build-clean" },
			{ type: "item", id: "clean-build", label: "Clean Build" },
		],
	},
	{
		id: "tools",
		label: "Tools",
		items: [
			{
				type: "item",
				id: "prepare-project",
				label: "Prepare Project Environment...",
				shortcut: "prepare-project",
			},
			{ type: "item", id: "board-settings", label: "Board Settings..." },
			{ type: "item", id: "serial-monitor", label: "Serial Monitor" },
		],
	},
	{
		id: "window",
		label: "Window",
		items: [
			{ type: "item", id: "reset-layout", label: "Reset Layout" },
			{ type: "separator", id: "window-panels" },
			{ type: "item", id: "next-panel", label: "Next Panel" },
		],
	},
	{
		id: "help",
		label: "Help",
		items: [
			{ type: "item", id: "documentation", label: "Documentation" },
			{ type: "separator", id: "help-about" },
			{ type: "item", id: "about", label: "About Pulse IDE" },
		],
	},
];

interface FileMenuState {
	busy: boolean;
	canSave: boolean;
	canClose: boolean;
}

export function getApplicationMenus(
	recentProjects: RecentProject[],
	{ busy, canSave, canClose }: FileMenuState,
): MenuDefinition[] {
	const recentItems: MenuEntry[] = recentProjects.map(({ path, name }) => ({
		type: "item",
		id: `recent:${path}`,
		label: name,
		title: path,
		action: () => openRecentProject(path),
	}));
	if (recentItems.length) {
		recentItems.push(
			{ type: "separator", id: "recent-separator" },
			{
				type: "item",
				id: "clear-recent-projects",
				label: "Clear Recent",
				action: () => useRecentProjectsStore.getState().clearProjects(),
			},
		);
	}

	return applicationMenus.map((menu) =>
		menu.id === "file"
			? {
					...menu,
					items: menu.items.map((item) => {
						if (item.type === "submenu" && item.id === "recent-projects")
							return {
								...item,
								disabled: busy,
								items: recentItems.length ? recentItems : item.items,
							};
						if (item.type === "submenu" && item.id === "new")
							return { ...item, disabled: busy };
						if (item.type !== "item") return item;
						switch (item.id) {
							case "save-project":
							case "save-project-as":
								return { ...item, disabled: busy || !canSave };
							case "close-project":
								return { ...item, disabled: busy || !canClose };
							case "open-project":
							case "exit":
								return { ...item, disabled: busy };
							default:
								return item;
						}
					}),
				}
			: menu,
	);
}
