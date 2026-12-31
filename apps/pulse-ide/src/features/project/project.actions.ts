import { useGraphStore } from "../graph-editor/graph.store";
import { openNewProjectWindow } from "../project-creation/project-creation.api";
import { closeMainWindow, selectProjectFile } from "./project.api";
import { withProjectGuard } from "./project.guard";
import { blurActiveInput, commitActiveInput } from "./project.inputs";

let selectingProject = false;

export async function saveCurrentProject(choosePath = false): Promise<boolean> {
	if (!(await commitActiveInput())) return false;
	return useGraphStore.getState().saveProject({ choosePath });
}

export async function openProjectFromFile(): Promise<boolean> {
	if (selectingProject) return false;
	selectingProject = true;
	try {
		blurActiveInput();
		const path = await selectProjectFile(
			useGraphStore.getState().projectPath ?? undefined,
		);
		if (path === null) return false;
		return await openProjectAtPath(path);
	} catch (reason) {
		console.error("Failed to open project:", reason);
		return false;
	} finally {
		selectingProject = false;
	}
}

function openProjectAtPath(path: string): Promise<boolean> {
	return withProjectGuard(() => useGraphStore.getState().openProject(path));
}

export function openRecentProject(path: string): Promise<boolean> {
	if (selectingProject) return Promise.resolve(false);
	if (useGraphStore.getState().projectPath === path)
		return Promise.resolve(true);
	return openProjectAtPath(path);
}

export function createNewProject(): Promise<boolean> {
	return withProjectGuard(openNewProjectWindow);
}

export function closeCurrentProject(): Promise<boolean> {
	return withProjectGuard(() => useGraphStore.getState().closeProject());
}

export function closeApplication(): Promise<boolean> {
	return withProjectGuard(closeMainWindow);
}
