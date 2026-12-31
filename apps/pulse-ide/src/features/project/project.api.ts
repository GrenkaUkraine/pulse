import { invoke } from "@tauri-apps/api/core";
import { documentDir, join } from "@tauri-apps/api/path";
import { open, save } from "@tauri-apps/plugin-dialog";
import { subscribeChannel } from "../../shared/lib/subscribe-channel";
import type { GraphSnapshot } from "../graph-editor/graph.api";

export function saveProject(
	graphId: string,
	path?: string,
): Promise<GraphSnapshot> {
	return invoke("save_project", { graphId, path });
}

export async function selectSaveProjectFile(
	name: string,
	currentPath?: string | null,
): Promise<string | null> {
	const fileName =
		Array.from(name, (character) =>
			character.charCodeAt(0) < 32 || '<>:"/\\|?*'.includes(character)
				? "_"
				: character,
		)
			.join("")
			.replace(/[. ]+$/, "") || "Untitled";
	return save({
		title: currentPath === undefined ? "Save Project" : "Save Project As",
		defaultPath:
			currentPath ?? (await join(await documentDir(), `${fileName}.pulse`)),
		filters: [{ name: "Pulse Project", extensions: ["pulse"] }],
	});
}

export function closeProject(): Promise<GraphSnapshot> {
	return invoke("close_project");
}

export function closeMainWindow(): Promise<void> {
	return invoke("close_main_window");
}

export type ProjectEvent = "opened" | "contentsChanged" | "closeRequested";

export function watchProjectEvents(onEvent: (event: ProjectEvent) => void) {
	return subscribeChannel<ProjectEvent, void>(
		(channel) => invoke("watch_project_events", { onEvent: channel }),
		(channelId) => invoke("unwatch_project_events", { channelId }),
		onEvent,
	);
}

export function selectProjectFile(
	defaultPath?: string,
): Promise<string | null> {
	return open({
		title: "Open Project",
		multiple: false,
		directory: false,
		filters: [{ name: "Pulse Project", extensions: ["pulse"] }],
		defaultPath,
	});
}

export function openProject(path: string): Promise<GraphSnapshot> {
	return invoke("open_project", { path });
}
