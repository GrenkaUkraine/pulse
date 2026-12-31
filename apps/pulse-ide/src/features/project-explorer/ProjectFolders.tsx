import {
	BoltIcon,
	ChevronRightIcon,
	CubeIcon,
	EllipsisHorizontalIcon,
	FolderIcon,
} from "@heroicons/react/24/outline";
import { DropdownMenu } from "@radix-ui/themes";
import { useState } from "react";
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

export type FolderEdit = { kind: "rename" | "move"; id: string };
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
	onEdit: (routine: RoutineSignature) => void;
	onDelete: (target: DeleteProjectTarget) => void;
}

type EditFolder = (edit: FolderEdit) => void;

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
	excludedId: string,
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

export default function ProjectFolders({
	folders,
	onEdit,
	onCreateFolder,
	disabled,
	routines,
}: {
	folders: readonly ProjectFolder[];
	onEdit: EditFolder;
	onCreateFolder: CreateFolder;
	disabled: boolean;
	routines: RoutineTree;
}) {
	const groups = foldersByParent(folders);
	const roots = groups.get(null) ?? [];
	return folderSections.map((section) => {
		const entries = roots.filter((folder) => folder.section === section);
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
							onEdit={onEdit}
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
	onEdit,
	onCreateFolder,
	disabled,
	routines,
}: {
	folder: ProjectFolder;
	groups: ReadonlyMap<string | null, ProjectFolder[]>;
	onEdit: EditFolder;
	onCreateFolder: CreateFolder;
	disabled: boolean;
	routines: RoutineTree;
}) {
	const [expanded, setExpanded] = useState(true);
	const children = groups.get(folder.id) ?? [];
	const folderRoutines = routines.routines.filter(
		(routine) => routine.folderId === folder.id,
	);
	const hasChildren = children.length > 0 || folderRoutines.length > 0;
	const title = (
		<>
			<ChevronRightIcon
				aria-hidden="true"
				className={cn(
					"size-3 shrink-0",
					!hasChildren && "invisible",
					expanded && "rotate-90",
				)}
			/>
			<FolderIcon
				aria-hidden="true"
				className="size-4 shrink-0 text-ui-muted"
			/>
			<span className="truncate" title={folder.name}>
				{folder.name}
			</span>
		</>
	);
	const titleClass =
		"flex min-w-0 flex-1 items-center gap-ui-2 px-ui-1 py-ui-1 text-left text-xs";
	return (
		<li>
			<div className="flex min-w-0 items-center rounded-ui-1 hover:bg-ui-gray-4">
				{hasChildren ? (
					<button
						type="button"
						aria-expanded={expanded}
						className={cn(titleClass, "focus-visible:outline-ui-accent")}
						onClick={() => setExpanded(!expanded)}
					>
						{title}
					</button>
				) : (
					<span className={titleClass}>{title}</span>
				)}
				<DropdownMenu.Root>
					<DropdownMenu.Trigger disabled={disabled}>
						<ToolbarButton
							icon={EllipsisHorizontalIcon}
							size="1"
							aria-label={`Options for ${folder.name}`}
							title="Folder options"
						/>
					</DropdownMenu.Trigger>
					<DropdownMenu.Content size="1" align="end">
						<DropdownMenu.Item
							onSelect={() => routines.onCreate(folder.section, folder.id)}
						>
							New {routineLabels[folder.section]}…
						</DropdownMenu.Item>
						<DropdownMenu.Item
							onSelect={() => onCreateFolder(folder.section, folder.id)}
						>
							New Folder…
						</DropdownMenu.Item>
						<DropdownMenu.Item
							onSelect={() => onEdit({ kind: "rename", id: folder.id })}
						>
							Rename…
						</DropdownMenu.Item>
						<DropdownMenu.Item
							onSelect={() => onEdit({ kind: "move", id: folder.id })}
						>
							Move to…
						</DropdownMenu.Item>
						<DropdownMenu.Separator />
						<DropdownMenu.Item
							color="red"
							disabled={hasChildren}
							onSelect={() =>
								routines.onDelete({
									kind: "folder",
									id: folder.id,
									name: folder.name,
								})
							}
						>
							Delete Folder…
						</DropdownMenu.Item>
					</DropdownMenu.Content>
				</DropdownMenu.Root>
			</div>
			{expanded && hasChildren && (
				<ul className="ml-ui-2 border-l border-ui-border pl-ui-1">
					{children.map((child) => (
						<FolderRow
							key={child.id}
							folder={child}
							groups={groups}
							onEdit={onEdit}
							onCreateFolder={onCreateFolder}
							disabled={disabled}
							routines={routines}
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
	return (
		<li
			className={cn(
				"flex min-w-0 items-center rounded-ui-1 hover:bg-ui-gray-4",
				tree.activeId === routine.id && "bg-ui-accent-3",
			)}
		>
			<button
				type="button"
				aria-current={tree.activeId === routine.id ? "page" : undefined}
				className="flex min-w-0 flex-1 items-center gap-ui-2 px-ui-2 py-ui-1 text-left text-xs focus-visible:outline-ui-accent"
				title={routine.name}
				onClick={() => tree.onOpen(routine.id)}
			>
				<Icon aria-hidden="true" className="size-4 shrink-0 text-ui-muted" />
				<span className="truncate">{routine.name}</span>
			</button>
			<DropdownMenu.Root>
				<DropdownMenu.Trigger disabled={disabled}>
					<ToolbarButton
						icon={EllipsisHorizontalIcon}
						size="1"
						aria-label={`Options for ${routine.name}`}
					/>
				</DropdownMenu.Trigger>
				<DropdownMenu.Content size="1" align="end">
					<DropdownMenu.Item onSelect={() => tree.onEdit(routine)}>
						Properties…
					</DropdownMenu.Item>
					<DropdownMenu.Separator />
					<DropdownMenu.Item
						color="red"
						onSelect={() =>
							tree.onDelete({
								kind: "routine",
								id: routine.id,
								name: routine.name,
								title: routineLabels[routine.section],
							})
						}
					>
						Delete {routineLabels[routine.section]}…
					</DropdownMenu.Item>
				</DropdownMenu.Content>
			</DropdownMenu.Root>
		</li>
	);
}
