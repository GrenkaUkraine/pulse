import {
	ChevronRightIcon,
	EllipsisHorizontalIcon,
	FolderIcon,
} from "@heroicons/react/24/outline";
import { DropdownMenu } from "@radix-ui/themes";
import { useState } from "react";
import { cn } from "../../shared/lib/cn";
import { ToolbarButton } from "../../shared/ui/ToolbarButton";
import type {
	ProjectFolder,
	ProjectFolderSection,
} from "../project/project.types";

export const folderSections = ["functions", "events"] as const;

export const folderSectionLabels: Record<ProjectFolderSection, string> = {
	functions: "Functions",
	events: "Events",
};

export type FolderEdit =
	| { kind: "create"; section: ProjectFolderSection; parentId: string | null }
	| { kind: "rename" | "move"; id: string };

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
	disabled,
}: {
	folders: readonly ProjectFolder[];
	onEdit: EditFolder;
	disabled: boolean;
}) {
	const groups = foldersByParent(folders);
	const roots = groups.get(null) ?? [];
	return folderSections.map((section) => {
		const entries = roots.filter((folder) => folder.section === section);
		if (!entries.length) return null;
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
	disabled,
}: {
	folder: ProjectFolder;
	groups: ReadonlyMap<string | null, ProjectFolder[]>;
	onEdit: EditFolder;
	disabled: boolean;
}) {
	const [expanded, setExpanded] = useState(true);
	const children = groups.get(folder.id) ?? [];
	const title = (
		<>
			<ChevronRightIcon
				aria-hidden="true"
				className={cn(
					"size-3 shrink-0",
					!children.length && "invisible",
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
				{children.length ? (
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
							onSelect={() =>
								onEdit({
									kind: "create",
									section: folder.section,
									parentId: folder.id,
								})
							}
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
					</DropdownMenu.Content>
				</DropdownMenu.Root>
			</div>
			{expanded && children.length > 0 && (
				<ul className="ml-ui-2 border-l border-ui-border pl-ui-1">
					{children.map((child) => (
						<FolderRow
							key={child.id}
							folder={child}
							groups={groups}
							onEdit={onEdit}
							disabled={disabled}
						/>
					))}
				</ul>
			)}
		</li>
	);
}
