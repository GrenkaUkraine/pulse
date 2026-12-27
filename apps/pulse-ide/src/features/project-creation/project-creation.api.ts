import { invoke } from "@tauri-apps/api/core";
import { documentDir, join } from "@tauri-apps/api/path";
import { open } from "@tauri-apps/plugin-dialog";
import type { ProjectDraft } from "./project-creation.types";

export function openNewProjectWindow(): Promise<void> {
	return invoke("open_new_project_window");
}

export async function getDefaultProjectLocation(): Promise<string> {
	return join(await documentDir(), "PulseProjects");
}

export function selectProjectFolder(
	defaultPath: string,
): Promise<string | null> {
	return open({
		title: "Choose project folder",
		directory: true,
		multiple: false,
		defaultPath,
	});
}

export function createProject(draft: ProjectDraft): Promise<void> {
	return invoke("create_project", { ...draft, name: draft.name.trim() });
}
