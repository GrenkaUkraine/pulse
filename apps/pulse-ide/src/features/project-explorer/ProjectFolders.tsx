import {
	BoltIcon,
	ChevronRightIcon,
	CubeIcon,
	EllipsisHorizontalIcon,
	FolderIcon,
} from "@heroicons/react/24/outline";
import { ContextMenu, DropdownMenu } from "@radix-ui/themes";
import { type ReactNode, useState } from "react";
import { cn } from "../../shared/lib/cn";
import { ToolbarButton } from "../../shared/ui/ToolbarButton";
import type { RoutineSignature } from "../graph-editor/graph.api";
import type {
	ProjectFolder,
	ProjectFolderSection,
} from "../project/project.types";
import type { DeleteProjectTarget } from "./DeleteProjectItemDialog";

export const folderSections = ["functions", "events"] as const;

export const folderSectionLabels: Record<ProjectFolderSection, string> = {
	functions: "Functions",
	events: "Events",
};

import type { ProjectItemSelection } from "../graph-editor/state/types";

type CreateFolder = (section: ProjectFolderSection, parentId: string) => void;

export const routineLabels = {
	functions: "Function",
	events: "Event",
} as const satisfies Record<ProjectFolderSection, string>;

interface RoutineTree {
	routines: RoutineSignature[];
	activeId: string | null;
	onOpen: (id: string) => void;
	onCreate: (section: ProjectFolderSection, folderId: string | null) => void;
	selected: ProjectItemSelection | null;
	onSelect: (item: ProjectItemSelection) => void;
	nodeActions: (routine: RoutineSignature) => MenuItem[];
	onDelete: (target: DeleteProjectTarget) => void;
}

export function foldersByParent(folders: readonly ProjectFolder[]) {
	const groups = new Map<string | null, ProjectFolder[]>();
	for (const folder of folders) {
		const group = groups.get(folder.parentId) ?? [];
		group.push(folder);
		groups.set(folder.parentId, group);
	}
	for (const group of groups.values())
		group.sort((a, b) => a.name.localeCompare(b.name));
	return groups;
}

export function folderDestinations(
	folders: readonly ProjectFolder[],
	section: ProjectFolderSection,
	excludedId?: string,
) {
	const groups = foldersByParent(
		folders.filter((folder) => folder.section === section),
	);
	const destinations: { id: string; label: string }[] = [];
	function visit(parentId: string | null, prefix: string) {
		for (const folder of groups.get(parentId) ?? []) {
			if (folder.id === excludedId) continue;
			const label = prefix + folder.name;
			destinations.push({ id: folder.id, label });
			visit(folder.id, `${label} / `);
		}
	}
	visit(null, "");
	return destinations;
}

export interface MenuItem {
	label: string;
	select: () => void;
	disabled?: boolean;
	color?: "red";
}

interface FolderTreeProps {
	onCreateFolder: CreateFolder;
	disabled: boolean;
	routines: RoutineTree;
}

export default function ProjectFolders({
	folders,
	onCreateFolder,
	disabled,
	routines,
}: FolderTreeProps & {
	folders: readonly ProjectFolder[];
}) {
	const groups = foldersByParent(folders);
	return folderSections.map((section) => {
		const entries = (groups.get(null) ?? []).filter(
			(folder) => folder.section === section,
		);
		const rootRoutines = routines.routines.filter(
			(routine) => !routine.folderId && routine.section === section,
		);
		if (!entries.length && !rootRoutines.length) return null;
		return (
			<details key={section} open className="group/section mt-ui-1">
				<summary className="flex cursor-pointer list-none items-center gap-ui-2 rounded-ui-1 px-ui-2 py-ui-1 text-xs hover:bg-ui-gray-4 focus-visible:outline-ui-accent [&::-webkit-details-marker]:hidden">
					<ChevronRightIcon
						aria-hidden="true"
						className="size-3 shrink-0 group-open/section:rotate-90"
					/>
					{folderSectionLabels[section]}
				</summary>
				<ul className="ml-ui-2 border-l border-ui-border pl-ui-1">
					{entries.map((folder) => (
						<FolderRow
							key={folder.id}
							folder={folder}
							groups={groups}
							onCreateFolder={onCreateFolder}
							disabled={disabled}
							routines={routines}
						/>
					))}
					{rootRoutines.map((routine) => (
						<RoutineRow
							key={routine.id}
							routine={routine}
							tree={routines}
							disabled={disabled}
						/>
					))}
				</ul>
			</details>
		);
	});
}

function FolderRow({
	folder,
	groups,
	...tree
}: FolderTreeProps & {
	folder: ProjectFolder;
	groups: ReadonlyMap<string | null, ProjectFolder[]>;
}) {
	const [expanded, setExpanded] = useState(true);
	const { routines, disabled, onCreateFolder } = tree;
	const children = groups.get(folder.id) ?? [];
	const folderRoutines = routines.routines.filter(
		(routine) => routine.folderId === folder.id,
	);
	const hasChildren = children.length > 0 || folderRoutines.length > 0;
	const selected =
		routines.selected?.kind === "folder" && routines.selected.id === folder.id;
	const select = () => routines.onSelect({ kind: "folder", id: folder.id });
	const actions: MenuItem[] = [
		{
			label: `New ${routineLabels[folder.section]}…`,
			select: () => routines.onCreate(folder.section, folder.id),
		},
		{
			label: "New Folder…",
			select: () => onCreateFolder(folder.section, folder.id),
		},
		{
			label: "Delete Folder…",
			color: "red",
			disabled: hasChildren,
			select: () =>
				routines.onDelete({ kind: "folder", id: folder.id, name: folder.name }),
		},
	];
	return (
		<li>
			<div
				className={cn(
					"flex min-w-0 items-center rounded-ui-1 hover:bg-ui-gray-4",
					selected && "bg-ui-accent-3",
				)}
			>
				{hasChildren && (
					<button
						type="button"
						aria-label={`${expanded ? "Collapse" : "Expand"} ${folder.name}`}
						aria-expanded={expanded}
						className="shrink-0 px-ui-1 py-ui-1"
						onClick={() => setExpanded(!expanded)}
					>
						<ChevronRightIcon
							aria-hidden="true"
							className={cn("size-3", expanded && "rotate-90")}
						/>
					</button>
				)}
				<ProjectItemMenu
					name={folder.name}
					select={select}
					actions={actions}
					disabled={disabled}
				>
					<button
						type="button"
						aria-pressed={selected}
						onClick={select}
						onDoubleClick={
							hasChildren ? () => setExpanded(!expanded) : undefined
						}
						className={cn(itemClass, !hasChildren && "ml-5")}
					>
						<FolderIcon
							aria-hidden="true"
							className="size-4 shrink-0 text-ui-muted"
						/>
						<span className="truncate" title={folder.name}>
							{folder.name}
						</span>
					</button>
				</ProjectItemMenu>
			</div>
			{expanded && hasChildren && (
				<ul className="ml-ui-2 border-l border-ui-border pl-ui-1">
					{children.map((child) => (
						<FolderRow
							key={child.id}
							folder={child}
							groups={groups}
							{...tree}
						/>
					))}
					{folderRoutines.map((routine) => (
						<RoutineRow
							key={routine.id}
							routine={routine}
							tree={routines}
							disabled={disabled}
						/>
					))}
				</ul>
			)}
		</li>
	);
}

const itemClass =
	"flex min-w-0 flex-1 items-center gap-ui-2 px-ui-2 py-ui-1 text-left text-xs focus-visible:outline-ui-accent";

function RoutineRow({
	routine,
	tree,
	disabled,
}: {
	routine: RoutineSignature;
	tree: RoutineTree;
	disabled: boolean;
}) {
	const Icon = routine.section === "events" ? BoltIcon : CubeIcon;
	const selected =
		tree.selected?.kind === "routine" && tree.selected.id === routine.id;
	const select = () => tree.onSelect({ kind: "routine", id: routine.id });
	const actions: MenuItem[] = [
		{ label: "Open Graph", select: () => tree.onOpen(routine.id) },
		...tree.nodeActions(routine),
		{
			label: `Delete ${routineLabels[routine.section]}…`,
			color: "red",
			select: () =>
				tree.onDelete({
					kind: "routine",
					id: routine.id,
					name: routine.name,
					title: routineLabels[routine.section],
				}),
		},
	];
	return (
		<li
			className={cn(
				"flex min-w-0 items-center rounded-ui-1 hover:bg-ui-gray-4",
				selected
					? "bg-ui-accent-3"
					: tree.activeId === routine.id && "bg-ui-gray-3",
			)}
		>
			<ProjectItemMenu
				name={routine.name}
				select={select}
				actions={actions}
				disabled={disabled}
			>
				<button
					type="button"
					aria-pressed={selected}
					aria-current={tree.activeId === routine.id ? "page" : undefined}
					className={itemClass}
					title={routine.name}
					onClick={select}
					onDoubleClick={() => tree.onOpen(routine.id)}
				>
					<Icon aria-hidden="true" className="size-4 shrink-0 text-ui-muted" />
					<span className="truncate">{routine.name}</span>
				</button>
			</ProjectItemMenu>
		</li>
	);
}

function ProjectItemMenu({
	name,
	select,
	actions,
	disabled,
	children,
}: {
	name: string;
	select: () => void;
	actions: MenuItem[];
	disabled: boolean;
	children: ReactNode;
}) {
	return (
		<>
			<ContextMenu.Root
				onOpenChange={(open) => {
					if (open) select();
				}}
			>
				<ContextMenu.Trigger
					className="flex min-w-0 flex-1"
					disabled={disabled}
				>
					{children}
				</ContextMenu.Trigger>
				<ContextMenu.Content size="1">
					{actions.map((item) => (
						<ContextMenu.Item
							key={item.label}
							onSelect={item.select}
							disabled={item.disabled}
							color={item.color}
						>
							{item.label}
						</ContextMenu.Item>
					))}
				</ContextMenu.Content>
			</ContextMenu.Root>
			<DropdownMenu.Root
				onOpenChange={(open) => {
					if (open) select();
				}}
			>
				<DropdownMenu.Trigger disabled={disabled}>
					<ToolbarButton
						icon={EllipsisHorizontalIcon}
						size="1"
						aria-label={`Options for ${name}`}
					/>
				</DropdownMenu.Trigger>
				<DropdownMenu.Content size="1" align="end">
					{actions.map((item) => (
						<DropdownMenu.Item
							key={item.label}
							onSelect={item.select}
							disabled={item.disabled}
							color={item.color}
						>
							{item.label}
						</DropdownMenu.Item>
					))}
				</DropdownMenu.Content>
			</DropdownMenu.Root>
		</>
	);
}
