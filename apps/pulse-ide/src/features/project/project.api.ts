import { Channel, invoke } from "@tauri-apps/api/core";
import { documentDir, join } from "@tauri-apps/api/path";
import { open, save } from "@tauri-apps/plugin-dialog";
import type { GraphSnapshot } from "../graph-editor/graph.api";

export function saveProject(
	graphId: string,
	path?: string,
): Promise<GraphSnapshot> {
	return invoke("save_project", { graphId, path });
}

export async function selectSaveProjectFile(
	name: string,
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
		title: "Save Project",
		defaultPath: await join(await documentDir(), `${fileName}.pulse`),
		filters: [{ name: "Pulse Project", extensions: ["pulse"] }],
	});
}

export function closeProject(): Promise<GraphSnapshot> {
	return invoke("close_project");
}

export function closeMainWindow(): Promise<void> {
	return invoke("close_main_window");
}

export type ProjectEvent = "opened" | "closeRequested";

export function watchProjectEvents(
	onEvent: (event: ProjectEvent) => void,
): Promise<void> {
	const events = new Channel<ProjectEvent>();
	events.onmessage = onEvent;
	return invoke("watch_project_events", { onEvent: events });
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
