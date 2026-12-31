import { ChevronRightIcon } from "@heroicons/react/16/solid";
import { Menubar } from "radix-ui";
import { useShortcutStore } from "../../../app/shortcuts/shortcut.store";
import { getShortcutLabel } from "../../../app/shortcuts/shortcut.utils";
import type { MenuEntry } from "./menu.types";

export const menuContentClassName =
	"z-50 min-w-60 max-w-[calc(100vw-1rem)] max-h-[var(--radix-menubar-content-available-height)] overflow-y-auto rounded-ui-3 border border-ui-border bg-ui-panel p-ui-1 text-xs text-ui-foreground shadow-xl outline-none";

const menuItemClassName =
	"flex min-h-7.5 cursor-default select-none items-center gap-ui-2 rounded-ui-2 px-ui-2 py-ui-1 outline-none data-[highlighted]:bg-ui-accent-4 data-[state=open]:bg-ui-accent-4 data-[disabled]:pointer-events-none data-[disabled]:text-ui-gray-9";

const menuIconClassName =
	"inline-flex w-4 shrink-0 items-center justify-center text-ui-gray-11";

interface MenuItemsProps {
	items: MenuEntry[];
	container: HTMLElement | null;
	onClose: (restoreFocus?: boolean) => void;
	onSelect: (id: string, action?: () => unknown) => void;
}

export default function MenuItems({
	items,
	container,
	onClose,
	onSelect,
}: MenuItemsProps) {
	const bindings = useShortcutStore((state) => state.bindings);
	return items.map((item) => {
		if (item.type === "separator") {
			return (
				<Menubar.Separator
					key={item.id}
					className="mx-ui-2 my-ui-1 h-px bg-ui-border"
				/>
			);
		}
		if (item.type === "submenu") {
			return (
				<Menubar.Sub key={item.id}>
					<Menubar.SubTrigger
						disabled={item.disabled}
						className={menuItemClassName}
					>
						<span className={menuIconClassName} />
						<span className="min-w-0 flex-1 truncate">{item.label}</span>
						<ChevronRightIcon aria-hidden="true" className="size-3.5" />
					</Menubar.SubTrigger>
					<Menubar.Portal container={container}>
						<Menubar.SubContent
							data-application-menu
							className={menuContentClassName}
							sideOffset={4}
							alignOffset={-4}
							collisionPadding={8}
							onEscapeKeyDown={(event) => {
								event.preventDefault();
								onClose(true);
							}}
						>
							<MenuItems
								items={item.items}
								container={container}
								onClose={onClose}
								onSelect={onSelect}
							/>
						</Menubar.SubContent>
					</Menubar.Portal>
				</Menubar.Sub>
			);
		}
		const Icon = item.icon;
		const shortcut = item.shortcut
			? getShortcutLabel(bindings[item.shortcut])
			: undefined;
		return (
			<Menubar.Item
				key={item.id}
				className={menuItemClassName}
				disabled={item.disabled}
				title={item.title}
				onSelect={(event) => {
					event.preventDefault();
					onSelect(item.id, item.action);
				}}
			>
				<span className={menuIconClassName}>
					{Icon && <Icon aria-hidden="true" className="size-4" />}
				</span>
				<span className="min-w-0 flex-1 truncate">{item.label}</span>
				{shortcut && (
					<span className="ml-ui-5 whitespace-nowrap text-[11px] text-ui-gray-10">
						{shortcut}
					</span>
				)}
			</Menubar.Item>
		);
	});
}
