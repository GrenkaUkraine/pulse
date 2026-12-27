import { invoke } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";
import type { GraphSnapshot } from "../graph-editor/graph.api";

export function saveProject(graphId: string): Promise<void> {
	return invoke("save_project", { graphId });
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
