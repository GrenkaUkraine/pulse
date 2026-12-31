import { useBuildStore } from "../features/build/build.store";
import {
	useGraphStore,
	waitForGraphActions,
} from "../features/graph-editor/graph.store";
import {
	copyGraphSelection,
	duplicateGraphSelection,
	pasteGraphSelection,
	setGraphSelection,
} from "../features/graph-editor/graph-clipboard";
import { useOutputStore } from "../features/output/output.store";
import {
	closeApplication,
	closeCurrentProject,
	createNewProject,
	openProjectFromFile,
	saveCurrentProject,
} from "../features/project/project.actions";
import { openProjectPreparationWindow } from "../features/project-preparation/preparation.api";
import type { ShortcutId } from "./shortcuts/shortcut.types";

function changeHistory(type: "undo" | "redo") {
	const state = useGraphStore.getState();
	if (
		state.status !== "ready" ||
		state.openingProject ||
		state.pending > 0 ||
		state.nodes.some((node) => node.dragging)
	)
		return;
	if (type === "undo" ? state.canUndo : state.canRedo)
		void state.mutate({ type });
}

type ApplicationCommandId =
	| ShortcutId
	| "serial-monitor"
	| "run"
	| "errors"
	| "close-project"
	| "exit";

const commands: Partial<Record<ApplicationCommandId, () => unknown>> = {
	"serial-monitor": () => useOutputStore.getState().show("serial-monitor"),
	run: () => useOutputStore.getState().show("run"),
	errors: () => useOutputStore.getState().show("errors"),
	upload: () => useBuildStore.getState().start("upload"),
	"build-project": () => useBuildStore.getState().start(),
	"cancel-build": () => useBuildStore.getState().cancel(),
	"prepare-project": () =>
		waitForGraphActions().then(openProjectPreparationWindow),
	"new-project": createNewProject,
	"close-project": closeCurrentProject,
	exit: closeApplication,
	"open-project": openProjectFromFile,
	"save-project": saveCurrentProject,
	"save-all": saveCurrentProject,
	undo: () => changeHistory("undo"),
	redo: () => changeHistory("redo"),
	cut: () => copyGraphSelection(true),
	copy: () => {
		if (!window.getSelection()?.toString()) return copyGraphSelection();
	},
	paste: pasteGraphSelection,
	duplicate: duplicateGraphSelection,
	"select-all": () => setGraphSelection(true),
	"clear-selection": () => setGraphSelection(false),
	delete: () => {
		const state = useGraphStore.getState();
		const nodeIds = state.nodes
			.filter((node) => node.selected)
			.map((node) => node.id);
		const edgeIds = state.edges
			.filter((edge) => edge.selected)
			.map((edge) => edge.id);
		if (nodeIds.length || edgeIds.length) {
			return state.mutate({ type: "deleteElements", nodeIds, edgeIds });
		}
	},
};

export function hasApplicationCommand(id: string): boolean {
	return Object.keys(commands).includes(id);
}

export function runApplicationCommand(id: string): boolean {
	if (!hasApplicationCommand(id)) return false;
	const command = commands[id as ApplicationCommandId];
	if (!command) return false;
	try {
		void Promise.resolve(command()).catch(console.error);
	} catch (error) {
		console.error(error);
	}
	return true;
}
