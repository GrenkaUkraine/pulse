import { useGraphStore } from "../graph-editor/graph.store";
import { openNewProjectWindow } from "../project-creation/project-creation.api";
import { closeMainWindow, selectProjectFile } from "./project.api";
import { withProjectGuard } from "./project.guard";
import { commitActiveInput } from "./project.inputs";

export { commitActiveInput } from "./project.inputs";

let selectingProject = false;

export function saveCurrentProject(): Promise<boolean> {
	commitActiveInput();
	return useGraphStore.getState().saveProject();
}

export async function openProjectFromFile(): Promise<boolean> {
	if (selectingProject) return false;
	selectingProject = true;
	try {
		commitActiveInput();
		const path = await selectProjectFile(
			useGraphStore.getState().projectPath ?? undefined,
		);
		if (path === null) return false;
		return await withProjectGuard(() =>
			useGraphStore.getState().openProject(path),
		);
	} catch (reason) {
		console.error("Failed to open project:", reason);
		return false;
	} finally {
		selectingProject = false;
	}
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
