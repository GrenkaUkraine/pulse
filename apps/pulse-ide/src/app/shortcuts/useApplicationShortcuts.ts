import { useEffect } from "react";
import {
	hasApplicationCommand,
	runApplicationCommand,
} from "../application.commands";
import { defaultShortcuts } from "./shortcut.defaults";
import { useShortcutStore } from "./shortcut.store";
import type { ShortcutId } from "./shortcut.types";
import { matchesShortcut } from "./shortcut.utils";

export function useApplicationShortcuts() {
	useEffect(() => {
		function onKeyDown(event: KeyboardEvent) {
			if (event.defaultPrevented || event.isComposing) return;
			const editing =
				event.target instanceof Element &&
				Boolean(
					event.target.closest(
						"input, textarea, select, [contenteditable]:not([contenteditable='false'])",
					),
				);
			const dialog =
				event.target instanceof Element &&
				event.target.closest('[role="dialog"]');
			const bindings = useShortcutStore.getState().bindings;
			for (const id of Object.keys(defaultShortcuts) as ShortcutId[]) {
				if (!hasApplicationCommand(id)) continue;
				if ((editing || dialog) && !defaultShortcuts[id].allowInInput) continue;
				if (id === "copy" && window.getSelection()?.toString()) continue;
				if (!bindings[id].some((binding) => matchesShortcut(event, binding)))
					continue;
				if (event.repeat) {
					event.preventDefault();
					return;
				}
				if (runApplicationCommand(id)) event.preventDefault();
				return;
			}
		}
		window.addEventListener("keydown", onKeyDown, true);
		return () => window.removeEventListener("keydown", onKeyDown, true);
	}, []);
}
