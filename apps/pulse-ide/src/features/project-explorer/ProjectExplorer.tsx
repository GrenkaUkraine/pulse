import {
	ChevronRightIcon,
	CircleStackIcon,
	DocumentTextIcon,
	EllipsisVerticalIcon,
	FolderIcon,
	PlusIcon,
} from "@heroicons/react/24/outline";
import { DropdownMenu, ScrollArea, Text } from "@radix-ui/themes";
import { invoke } from "@tauri-apps/api/core";
import { message } from "@tauri-apps/plugin-dialog";
import { useState } from "react";
import { cn } from "../../shared/lib/cn";
import PanelContainer from "../../shared/ui/PanelContainer";
import { ToolbarButton } from "../../shared/ui/ToolbarButton";
import type { RoutineSignature } from "../graph-editor/graph.api";
import {
	flushGraphChanges,
	selectGraphScope,
	useGraphStore,
} from "../graph-editor/graph.store";
import { useGraphNodePlacement } from "../graph-editor/graph-focus";
import { isNodeAvailable } from "../graph-editor/node.types";
import { commitActiveInput } from "../project/project.inputs";
import type {
	ProjectFolder,
	ProjectFolderSection,
} from "../project/project.types";
import DeleteProjectItemDialog, {
	type DeleteProjectTarget,
} from "./DeleteProjectItemDialog";
import {
	type GeneratedEntry,
	type GeneratedPreview,
	groupGeneratedFiles,
} from "./generated-files";
import ProjectFolders, {
	folderSectionLabels,
	folderSections,
	type MenuItem,
	routineLabels,
} from "./ProjectFolders";

const noFolders: readonly ProjectFolder[] = [];

const rowClass =
	"flex w-full min-w-0 items-center gap-ui-2 rounded-ui-1 px-ui-2 py-ui-1 text-left text-xs hover:bg-ui-gray-4 focus-visible:outline-ui-accent";

interface ProjectExplorerProps {
	showGenerated: boolean;
	onShowGenerated: (show: boolean) => void;
	preview: GeneratedPreview;
	activePath: string | null;
	onSelectItem: () => void;
	onUseGraph: () => void;
	onOpenGraph: (id: string | null) => void;
	onOpenFile: (path: string) => void;
}

export default function ProjectExplorer({
	showGenerated,
	onShowGenerated,
	preview,
	activePath,
	onSelectItem,
	onUseGraph,
	onOpenGraph,
	onOpenFile,
}: ProjectExplorerProps) {
	const graphId = useGraphStore((state) => state.graphId);
	const activeRoutine = useGraphStore((state) => state.activeRoutine);
	const routines = useGraphStore((state) => state.routines);
	const selected = useGraphStore((state) => state.selectedProjectItem);
	const definitions = useGraphStore((state) => state.nodeDefinitions);
	const nodes = useGraphStore((state) => state.nodes);
	const scope = useGraphStore(selectGraphScope);
	const getPlacement = useGraphNodePlacement();

	function nodeActions(routine: RoutineSignature): MenuItem[] {
		function entry(label: string, typeId: string, allowed = true): MenuItem {
			const available = definitions.some(
				(node) => node.id === typeId && isNodeAvailable(node.kind, scope),
			);
			return {
				label,
				disabled: !allowed || !available,
				select: () => {
					const state = useGraphStore.getState();
					const position = getPlacement();
					const definition = state.nodeDefinitions.find(
						(node) => node.id === typeId,
					);
					if (
						!position ||
						state.graphId !== graphId ||
						state.activeRoutine !== activeRoutine ||
						!definition ||
						!isNodeAvailable(definition.kind, selectGraphScope(state))
					)
						return;
					if (
						typeId.startsWith("routine.on.") &&
						state.nodes.some((node) => node.data.typeId === typeId)
					)
						return;
					onUseGraph();
					void state.mutate({ type: "createNode", typeId, position });
				},
			};
		}
		const call = `routine.call.${routine.id}`;
		if (routine.section === "functions") return [entry("Add Call", call)];
		const on = `routine.on.${routine.id}`;
		return [
			entry("Add Trigger", call),
			entry(
				"Add On",
				on,
				scope === "main" && !nodes.some((node) => node.data.typeId === on),
			),
		];
	}
	async function openCreationWindow(
		kind: "routine" | "folder",
		section: ProjectFolderSection,
		folderId: string | null,
	) {
		if (
			!graphId ||
			!editable ||
			!(await commitActiveInput()) ||
			!(await flushGraphChanges())
		)
			return;
		const state = useGraphStore.getState();
		if (
			state.graphId !== graphId ||
			state.openingProject ||
			state.transitioning ||
			state.saving
		)
			return;
		try {
			await invoke("open_project_item_window", {
				graphId,
				kind,
				section,
				folderId,
			});
		} catch (error) {
			await message(String(error), {
				title: "Cannot open creation window",
				kind: "error",
			}).catch(console.error);
		}
	}
	const folders = useGraphStore((state) => state.project?.folders ?? noFolders);
	const editable = useGraphStore(
		(state) =>
			state.status === "ready" && !state.openingProject && !state.transitioning,
	);
	const [deleting, setDeleting] = useState<{
		graphId: string;
		target: DeleteProjectTarget;
	} | null>(null);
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
										void openCreationWindow("routine", section, null)
									}
								>
									New {routineLabels[section]}…
								</DropdownMenu.Item>
							))}
							{folderSections.map((section) => (
								<DropdownMenu.Item
									key={section}
									onSelect={() =>
										void openCreationWindow("folder", section, null)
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
						aria-current={
							activePath === null && activeRoutine === null ? "page" : undefined
						}
						className={cn(
							rowClass,
							activePath === null && activeRoutine === null && "bg-ui-accent-3",
						)}
						onClick={() => onOpenGraph(null)}
					>
						<CircleStackIcon
							aria-hidden="true"
							className="size-4 shrink-0 text-ui-muted"
						/>
						Main Graph
					</button>
					<ProjectFolders
						folders={folders}
						onCreateFolder={(section, folderId) =>
							void openCreationWindow("folder", section, folderId)
						}
						disabled={!editable}
						routines={{
							routines,
							activeId: activePath === null ? activeRoutine : null,
							onOpen: onOpenGraph,
							onCreate: (section, folderId) =>
								void openCreationWindow("routine", section, folderId),
							selected,
							nodeActions,
							onSelect: (item) => {
								useGraphStore.getState().selectProjectItem(item);
								onSelectItem();
							},
							onDelete: (target) => {
								if (graphId && editable) setDeleting({ graphId, target });
							},
						}}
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
			{deleting?.graphId === graphId && (
				<DeleteProjectItemDialog
					key={deleting.target.id}
					graphId={deleting.graphId}
					target={deleting.target}
					onClose={() => setDeleting(null)}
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
