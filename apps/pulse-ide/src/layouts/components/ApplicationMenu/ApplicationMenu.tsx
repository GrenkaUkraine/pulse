import { Menubar } from "radix-ui";
import { useRef, useState } from "react";
import LogoPulse from "../../../assets/LogoPulse.svg?react";
import { useGraphStore } from "../../../features/graph-editor/graph.store";
import { useRecentProjectsStore } from "../../../features/project/recent-projects.store";
import MenuItems, { menuContentClassName } from "./MenuItems";
import { getApplicationMenus } from "./menu.data";

interface ApplicationMenuProps {
	onClose: (restoreFocus?: boolean) => void;
	onSelect: (id: string, action?: () => unknown) => void;
}

export default function ApplicationMenu({
	onClose,
	onSelect,
}: ApplicationMenuProps) {
	const recentProjects = useRecentProjectsStore((state) => state.projects);
	const busy = useGraphStore(
		(state) => state.saving || state.openingProject || state.transitioning,
	);
	const canSave = useGraphStore(
		(state) => state.status === "ready" && state.graphId !== null,
	);
	const canClose = useGraphStore((state) =>
		Boolean(state.projectPath || state.dirty || state.pending),
	);
	const [activeMenu, setActiveMenu] = useState("file");
	const root = useRef<HTMLDivElement>(null);
	const container = document.querySelector<HTMLElement>(".radix-themes");

	return (
		<div ref={root} className="flex min-w-0 items-center gap-ui-3 px-ui-2">
			<LogoPulse
				role="img"
				aria-label="Pulse IDE"
				className="size-8 shrink-0"
			/>
			<Menubar.Root
				aria-label="Application menu"
				className="flex min-w-0 items-center gap-0.5 overflow-x-auto [scrollbar-width:none] [&::-webkit-scrollbar]:hidden"
				loop
				value={activeMenu}
				onValueChange={(value) => {
					if (value) setActiveMenu(value);
					else onClose(true);
				}}
			>
				{getApplicationMenus(recentProjects, { busy, canSave, canClose }).map(
					(menu) => (
						<Menubar.Menu key={menu.id} value={menu.id}>
							<Menubar.Trigger className="h-7 shrink-0 whitespace-nowrap rounded-ui-2 px-ui-2 text-xs text-ui-muted outline-none hover:bg-ui-gray-4 hover:text-ui-foreground focus-visible:bg-ui-gray-4 focus-visible:text-ui-foreground data-[state=open]:bg-ui-gray-4 data-[state=open]:text-ui-foreground">
								{menu.label}
							</Menubar.Trigger>
							<Menubar.Portal container={container}>
								<Menubar.Content
									data-application-menu
									className={menuContentClassName}
									align="start"
									sideOffset={7}
									collisionPadding={8}
									onCloseAutoFocus={(event) => event.preventDefault()}
									onEscapeKeyDown={(event) => {
										event.preventDefault();
										onClose(true);
									}}
									onInteractOutside={(event) => {
										const target = event.target;
										if (
											target instanceof Element &&
											(root.current?.contains(target) ||
												target.closest("[data-application-menu]"))
										)
											return;
										event.preventDefault();
										onClose();
									}}
								>
									<MenuItems
										items={menu.items}
										container={container}
										onClose={onClose}
										onSelect={onSelect}
									/>
								</Menubar.Content>
							</Menubar.Portal>
						</Menubar.Menu>
					),
				)}
			</Menubar.Root>
		</div>
	);
}
