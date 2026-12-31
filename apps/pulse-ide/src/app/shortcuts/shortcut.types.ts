export type ShortcutId =
	| "upload"
	| "build-project"
	| "cancel-build"
	| "prepare-project"
	| "new-project"
	| "open-project"
	| "save-project"
	| "save-project-as"
	| "close-project"
	| "undo"
	| "redo"
	| "cut"
	| "copy"
	| "paste"
	| "duplicate"
	| "clear-selection"
	| "delete"
	| "select-all"
	| "full-screen";

export interface ShortcutBinding {
	code: string;
	primary?: boolean;
	shift?: boolean;
	alt?: boolean;
}

export interface ShortcutDefinition {
	title: string;
	bindings: ShortcutBinding[];
	allowInInput?: boolean;
}
