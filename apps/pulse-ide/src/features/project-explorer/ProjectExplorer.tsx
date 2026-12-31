import {
	ChevronRightIcon,
	CircleStackIcon,
	DocumentTextIcon,
	EllipsisVerticalIcon,
	FolderIcon,
	PlusIcon,
} from "@heroicons/react/24/outline";
import { DropdownMenu, ScrollArea, Text } from "@radix-ui/themes";
import { useState } from "react";
import { cn } from "../../shared/lib/cn";
import PanelContainer from "../../shared/ui/PanelContainer";
import { ToolbarButton } from "../../shared/ui/ToolbarButton";
import { useGraphStore } from "../graph-editor/graph.store";
import type { ProjectFolder } from "../project/project.types";
import {
	type GeneratedEntry,
	type GeneratedPreview,
	groupGeneratedFiles,
} from "./generated-files";
import ProjectFolderDialog from "./ProjectFolderDialog";
import ProjectFolders, {
	type FolderEdit,
	folderSectionLabels,
	folderSections,
} from "./ProjectFolders";

const noFolders: readonly ProjectFolder[] = [];

const rowClass =
	"flex w-full min-w-0 items-center gap-ui-2 rounded-ui-1 px-ui-2 py-ui-1 text-left text-xs hover:bg-ui-gray-4 focus-visible:outline-ui-accent";

interface ProjectExplorerProps {
	showGenerated: boolean;
	onShowGenerated: (show: boolean) => void;
	preview: GeneratedPreview;
	activePath: string | null;
	onOpenGraph: () => void;
	onOpenFile: (path: string) => void;
}

export default function ProjectExplorer({
	showGenerated,
	onShowGenerated,
	preview,
	activePath,
	onOpenGraph,
	onOpenFile,
}: ProjectExplorerProps) {
	const graphId = useGraphStore((state) => state.graphId);
	const folders = useGraphStore((state) => state.project?.folders ?? noFolders);
	const editable = useGraphStore(
		(state) =>
			state.status === "ready" && !state.openingProject && !state.transitioning,
	);
	const [folderEdit, setFolderEdit] = useState<{
		graphId: string;
		edit: FolderEdit;
	} | null>(null);
	function editFolder(edit: FolderEdit) {
		if (graphId && editable) setFolderEdit({ graphId, edit });
	}
	return (
		<PanelContainer className="min-h-0">
			<div className="flex items-center justify-between gap-ui-2">
				<Text size="2" weight="bold">
					Project
				</Text>
				<div className="flex items-center gap-ui-1">
					<DropdownMenu.Root>
						<DropdownMenu.Trigger disabled={!editable || !graphId}>
							<ToolbarButton
								icon={PlusIcon}
								size="1"
								aria-label="Add to project"
								title="Add to project"
							/>
						</DropdownMenu.Trigger>
						<DropdownMenu.Content size="1" align="end">
							{folderSections.map((section) => (
								<DropdownMenu.Item
									key={section}
									onSelect={() =>
										editFolder({ kind: "create", section, parentId: null })
									}
								>
									New Folder in {folderSectionLabels[section]}…
								</DropdownMenu.Item>
							))}
						</DropdownMenu.Content>
					</DropdownMenu.Root>
					<DropdownMenu.Root>
						<DropdownMenu.Trigger>
							<ToolbarButton
								icon={EllipsisVerticalIcon}
								size="1"
								aria-label="Project options"
								title="Project options"
							/>
						</DropdownMenu.Trigger>
						<DropdownMenu.Content size="1" align="end">
							<DropdownMenu.CheckboxItem
								checked={showGenerated}
								onCheckedChange={onShowGenerated}
							>
								Show Generated Files
							</DropdownMenu.CheckboxItem>
						</DropdownMenu.Content>
					</DropdownMenu.Root>
				</div>
			</div>
			<ScrollArea type="auto" scrollbars="vertical" className="min-h-0 flex-1">
				<nav aria-label="Project contents">
					<button
						type="button"
						aria-current={activePath === null ? "page" : undefined}
						className={cn(rowClass, activePath === null && "bg-ui-accent-3")}
						onClick={onOpenGraph}
					>
						<CircleStackIcon
							aria-hidden="true"
							className="size-4 shrink-0 text-ui-muted"
						/>
						Main Graph
					</button>
					<ProjectFolders
						folders={folders}
						onEdit={editFolder}
						disabled={!editable}
					/>
					{showGenerated && (
						<details open className="group/generated mt-ui-1">
							<summary
								className={cn(
									rowClass,
									"cursor-pointer list-none [&::-webkit-details-marker]:hidden",
								)}
							>
								<ChevronRightIcon
									aria-hidden="true"
									className="size-3 shrink-0 group-open/generated:rotate-90"
								/>
								<span className="truncate">Generated Files</span>
							</summary>
							{preview.status === "ready" ? (
								<GeneratedTree
									entries={groupGeneratedFiles(Object.keys(preview.files))}
									activePath={activePath}
									onOpenFile={onOpenFile}
								/>
							) : (
								<p
									role="status"
									className="break-words px-ui-2 py-ui-1 text-xs text-ui-muted"
								>
									{preview.status === "error"
										? preview.message
										: "Generating files…"}
								</p>
							)}
						</details>
					)}
				</nav>
			</ScrollArea>
			{folderEdit?.graphId === graphId && (
				<ProjectFolderDialog
					edit={folderEdit.edit}
					graphId={folderEdit.graphId}
					folders={folders}
					onClose={() => setFolderEdit(null)}
				/>
			)}
		</PanelContainer>
	);
}

function GeneratedTree({
	entries,
	activePath,
	onOpenFile,
}: {
	entries: GeneratedEntry[];
	activePath: string | null;
	onOpenFile: (path: string) => void;
}) {
	return (
		<ul className="ml-ui-2 border-l border-ui-border pl-ui-1">
			{entries.map((entry) => (
				<li key={entry.path}>
					{entry.kind === "folder" ? (
						<details open className="group/folder">
							<summary
								title={entry.path}
								className={cn(
									rowClass,
									"cursor-pointer list-none [&::-webkit-details-marker]:hidden",
								)}
							>
								<ChevronRightIcon
									aria-hidden="true"
									className="size-3 shrink-0 group-open/folder:rotate-90"
								/>
								<FolderIcon
									aria-hidden="true"
									className="size-4 shrink-0 text-ui-muted"
								/>
								<span className="truncate">{entry.name}</span>
							</summary>
							<GeneratedTree
								entries={entry.entries}
								activePath={activePath}
								onOpenFile={onOpenFile}
							/>
						</details>
					) : (
						<button
							type="button"
							title={entry.path}
							aria-current={activePath === entry.path ? "page" : undefined}
							className={cn(
								rowClass,
								activePath === entry.path && "bg-ui-accent-3",
							)}
							onClick={() => onOpenFile(entry.path)}
						>
							<DocumentTextIcon
								aria-hidden="true"
								className="size-4 shrink-0 text-ui-muted"
							/>
							<span className="truncate">{entry.name}</span>
						</button>
					)}
				</li>
			))}
		</ul>
	);
}
