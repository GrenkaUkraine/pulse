import { Select, TextField } from "@radix-ui/themes";
import type { ProjectFolderSection } from "../../../project/project.types";
import { useEditableField } from "../../../project/useEditableField";
import {
	folderDestinations,
	folderSectionLabels,
} from "../../../project-explorer/ProjectFolders";
import { useGraphStore } from "../../graph.store";
import PropertyRow from "../shared/PropertyRow";

const root = "section-root";

export default function ProjectItemFields({
	name,
	section,
	location,
	excludedFolder,
	onRename,
	onMove,
}: {
	name: string;
	section: ProjectFolderSection;
	location: string | null;
	excludedFolder?: string;
	onRename: (name: string) => Promise<boolean>;
	onMove: (folderId: string | null) => void;
}) {
	const folders = useGraphStore((state) => state.project?.folders);
	const field = useEditableField({
		value: name,
		parse: (draft) => draft.trim() || undefined,
		onCommit: onRename,
	});
	const destinations = folderDestinations(
		folders ?? [],
		section,
		excludedFolder,
	);
	return (
		<div className="flex flex-col gap-ui-3 py-ui-2">
			<PropertyRow title="Name">
				<TextField.Root size="1" aria-label="Name" {...field} />
			</PropertyRow>
			<PropertyRow title="Folder">
				<Select.Root
					size="1"
					value={location ?? root}
					onValueChange={(id) => {
						const next = id === root ? null : id;
						if (next !== location) onMove(next);
					}}
				>
					<Select.Trigger aria-label="Folder" />
					<Select.Content>
						<Select.Item value={root}>
							{folderSectionLabels[section]}
						</Select.Item>
						{destinations.map(({ id, label }) => (
							<Select.Item key={id} value={id}>
								{label}
							</Select.Item>
						))}
					</Select.Content>
				</Select.Root>
			</PropertyRow>
		</div>
	);
}
