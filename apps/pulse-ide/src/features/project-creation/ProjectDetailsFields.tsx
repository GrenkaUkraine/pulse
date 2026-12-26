import { FolderOpenIcon } from "@heroicons/react/24/outline";
import { TextField } from "@radix-ui/themes";
import { type Ref, useId } from "react";
import { ToolbarButton } from "../../shared/ui/ToolbarButton";
import type { ProjectDraft } from "./project-creation.types";

interface ProjectDetailsFieldsProps {
	draft: ProjectDraft;
	onChange: (values: Partial<ProjectDraft>) => void;
	nameRef: Ref<HTMLInputElement>;
	onBrowse: () => void;
	isSelectingFolder: boolean;
}

export default function ProjectDetailsFields({
	draft,
	onChange,
	nameRef,
	onBrowse,
	isSelectingFolder,
}: ProjectDetailsFieldsProps) {
	const id = useId();

	return (
		<div className="flex flex-col gap-ui-4">
			<div className="flex flex-col gap-ui-2">
				<label htmlFor={`${id}-name`} className="text-xs text-ui-muted">
					Name
				</label>
				<TextField.Root
					ref={nameRef}
					id={`${id}-name`}
					value={draft.name}
					onChange={(event) => onChange({ name: event.target.value })}
					placeholder="My Project"
					autoComplete="off"
				/>
			</div>
			<div className="flex flex-col gap-ui-2">
				<label htmlFor={`${id}-location`} className="text-xs text-ui-muted">
					Location
				</label>
				<TextField.Root
					id={`${id}-location`}
					value={draft.location}
					onChange={(event) => onChange({ location: event.target.value })}
					placeholder="Choose a project folder"
					autoComplete="off"
					spellCheck={false}
				>
					<TextField.Slot side="right">
						<ToolbarButton
							icon={FolderOpenIcon}
							size="1"
							aria-label="Browse project folder"
							title="Browse project folder"
							onClick={onBrowse}
							disabled={isSelectingFolder}
						/>
					</TextField.Slot>
				</TextField.Root>
			</div>
		</div>
	);
}
