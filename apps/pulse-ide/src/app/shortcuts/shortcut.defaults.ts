import type { ShortcutDefinition, ShortcutId } from "./shortcut.types";

export const defaultShortcuts: Record<ShortcutId, ShortcutDefinition> = {
	upload: {
		title: "Upload to Board",
		bindings: [{ code: "KeyU", primary: true }],
		allowInInput: true,
	},
	"build-project": {
		title: "Build Project",
		bindings: [{ code: "F9", primary: true }],
		allowInInput: true,
	},
	"cancel-build": { title: "Cancel Build", bindings: [] },
	"prepare-project": { title: "Prepare Project Environment", bindings: [] },
	"new-project": {
		title: "New Project",
		bindings: [{ code: "KeyN", primary: true }],
	},
	"open-project": {
		title: "Open Project",
		bindings: [{ code: "KeyO", primary: true }],
		allowInInput: true,
	},
	"save-project": {
		title: "Save Project",
		bindings: [{ code: "KeyS", primary: true }],
		allowInInput: true,
	},
	"save-project-as": {
		title: "Save Project As",
		bindings: [{ code: "KeyS", primary: true, shift: true }],
		allowInInput: true,
	},
	"close-project": {
		title: "Close Project",
		bindings: [{ code: "KeyW", primary: true }],
	},
	undo: { title: "Undo", bindings: [{ code: "KeyZ", primary: true }] },
	redo: {
		title: "Redo",
		bindings: [
			{ code: "KeyZ", primary: true, shift: true },
			{ code: "KeyY", primary: true },
		],
	},
	cut: { title: "Cut", bindings: [{ code: "KeyX", primary: true }] },
	copy: { title: "Copy", bindings: [{ code: "KeyC", primary: true }] },
	paste: { title: "Paste", bindings: [{ code: "KeyV", primary: true }] },
	duplicate: {
		title: "Duplicate",
		bindings: [{ code: "KeyD", primary: true }],
	},
	"clear-selection": { title: "Deselect All", bindings: [{ code: "Escape" }] },
	delete: {
		title: "Delete",
		bindings: [{ code: "Delete" }, { code: "Backspace" }],
	},
	"select-all": {
		title: "Select All",
		bindings: [{ code: "KeyA", primary: true }],
	},
	"full-screen": { title: "Full Screen", bindings: [{ code: "F11" }] },
};
