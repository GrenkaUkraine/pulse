import { useGraphStore } from "../graph-editor/graph.store";
import { selectProjectFile } from "./project.api";

let selectingProject = false;

export function commitActiveInput() {
	const active = document.activeElement;
	if (
		active instanceof HTMLElement &&
		active.matches("input, textarea, [contenteditable='true']")
	) {
		active.blur();
		active.focus({ preventScroll: true });
	}
}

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
		return await useGraphStore.getState().openProject(path);
	} catch (reason) {
		console.error("Failed to open project:", reason);
		return false;
	} finally {
		selectingProject = false;
	}
}
