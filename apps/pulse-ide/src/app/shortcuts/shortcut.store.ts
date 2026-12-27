import { create } from "zustand";
import { defaultShortcuts } from "./shortcut.defaults";
import type { ShortcutBinding, ShortcutId } from "./shortcut.types";

function getDefaultBindings(): Record<ShortcutId, ShortcutBinding[]> {
	return Object.fromEntries(
		Object.entries(defaultShortcuts).map(([id, definition]) => [
			id,
			definition.bindings.map((binding) => ({ ...binding })),
		]),
	) as Record<ShortcutId, ShortcutBinding[]>;
}

interface ShortcutState {
	bindings: Record<ShortcutId, ShortcutBinding[]>;
	setBindings: (id: ShortcutId, bindings: ShortcutBinding[]) => void;
	resetBindings: () => void;
}

export const useShortcutStore = create<ShortcutState>((set) => ({
	bindings: getDefaultBindings(),
	setBindings(id, bindings) {
		set((state) => ({
			bindings: {
				...state.bindings,
				[id]: bindings.map((binding) => ({ ...binding })),
			},
		}));
	},
	resetBindings() {
		set({ bindings: getDefaultBindings() });
	},
}));
