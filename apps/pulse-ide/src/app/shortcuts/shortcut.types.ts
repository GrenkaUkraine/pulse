export type ShortcutId =
	| "upload"
	| "build-project"
	| "cancel-build"
	| "prepare-project"
	| "new-project"
	| "open-project"
	| "save-project"
	| "save-all"
	| "undo"
	| "redo"
	| "cut"
	| "copy"
	| "paste"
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
