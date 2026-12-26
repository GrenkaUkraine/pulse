import type { FolderOpenIcon } from "@heroicons/react/24/outline";

export type MenuEntry =
	| { type: "separator"; id: string }
	| {
			type: "item";
			id: string;
			label: string;
			shortcut?: string;
			icon?: typeof FolderOpenIcon;
			disabled?: boolean;
	  }
	| {
			type: "submenu";
			id: string;
			label: string;
			items: MenuEntry[];
	  };

export interface MenuDefinition {
	id: string;
	label: string;
	items: MenuEntry[];
}
