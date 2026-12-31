import { Button, Dialog, Select, Text, TextField } from "@radix-ui/themes";
import { type FormEvent, useState } from "react";
import { useGraphStore } from "../graph-editor/graph.store";
import type { ProjectFolder } from "../project/project.types";
import {
	type FolderEdit,
	folderDestinations,
	folderSectionLabels,
} from "./ProjectFolders";

const sectionRoot = "section-root";

export default function ProjectFolderDialog({
	edit,
	graphId,
	folders,
	onClose,
}: {
	edit: FolderEdit;
	graphId: string;
	folders: readonly ProjectFolder[];
	onClose: () => void;
}) {
	const current =
		edit.kind === "create"
			? undefined
			: folders.find((folder) => folder.id === edit.id);
	const section = edit.kind === "create" ? edit.section : current?.section;
	const [name, setName] = useState(current?.name ?? "");
	const [destination, setDestination] = useState(
		current?.parentId ?? sectionRoot,
	);
	const [submitting, setSubmitting] = useState(false);
	const [failed, setFailed] = useState(false);
	if (!section || (edit.kind !== "create" && !current)) return null;

	const parentId =
		edit.kind === "create"
			? edit.parentId
			: edit.kind === "rename"
				? (current?.parentId ?? null)
				: destination === sectionRoot
					? null
					: destination;
	const nextName = edit.kind === "move" ? (current?.name ?? "") : name.trim();
	const duplicate = folders.some(
		(folder) =>
			folder.id !== current?.id &&
			folder.section === section &&
			folder.parentId === parentId &&
			folder.name === nextName,
	);
	const unchanged =
		current?.name === nextName && current?.parentId === parentId;
	const destinations =
		edit.kind === "move" ? folderDestinations(folders, section, edit.id) : [];
	const location = parentId
		? folders.find((folder) => folder.id === parentId)?.name
		: folderSectionLabels[section];
	const validDestination =
		edit.kind !== "move" ||
		!parentId ||
		destinations.some(({ id }) => id === parentId);
	const canSubmit = Boolean(
		nextName &&
			location &&
			validDestination &&
			!duplicate &&
			!unchanged &&
			!submitting,
	);

	async function submit(event: FormEvent<HTMLFormElement>) {
		event.preventDefault();
		const graph = useGraphStore.getState();
		if (!canSubmit || !section || graph.graphId !== graphId) return;
		setSubmitting(true);
		setFailed(false);
		let saved: boolean;
		switch (edit.kind) {
			case "create":
				saved = await graph.mutate({
					type: "addProjectFolder",
					folder: {
						id: crypto.randomUUID(),
						section,
						parentId,
						name: nextName,
					},
				});
				break;
			case "rename":
				saved = await graph.mutate({
					type: "renameProjectFolder",
					id: edit.id,
					name: nextName,
				});
				break;
			case "move":
				saved = await graph.mutate({
					type: "moveProjectFolder",
					id: edit.id,
					parentId,
				});
				break;
		}
		setSubmitting(false);
		if (saved) onClose();
		else setFailed(true);
	}

	const title =
		edit.kind === "create"
			? "New Folder"
			: edit.kind === "rename"
				? "Rename Folder"
				: "Move Folder";
	return (
		<Dialog.Root
			open
			onOpenChange={(open) => {
				if (!open && !submitting) onClose();
			}}
		>
			<Dialog.Content size="2" maxWidth="400px">
				<Dialog.Title>{title}</Dialog.Title>
				<Dialog.Description size="2" className="mb-ui-3">
					{edit.kind === "move" ? current?.name : location}
				</Dialog.Description>
				<form onSubmit={submit} className="flex flex-col gap-ui-3">
					{edit.kind === "move" ? (
						<Select.Root
							value={destination}
							onValueChange={setDestination}
							disabled={submitting}
						>
							<Select.Trigger aria-label="Destination folder" />
							<Select.Content>
								<Select.Item value={sectionRoot}>
									{folderSectionLabels[section]}
								</Select.Item>
								{destinations.map(({ id, label }) => (
									<Select.Item key={id} value={id}>
										{label}
									</Select.Item>
								))}
							</Select.Content>
						</Select.Root>
					) : (
						<TextField.Root
							aria-label="Folder name"
							placeholder="Folder name"
							value={name}
							onChange={(event) => setName(event.target.value)}
							disabled={submitting}
						/>
					)}
					{(duplicate || failed) && (
						<Text role="alert" size="1" color="red">
							{duplicate
								? "A folder with this name already exists here."
								: "Could not update the folder."}
						</Text>
					)}
					<div className="flex justify-end gap-ui-2">
						<Dialog.Close>
							<Button type="button" variant="soft" disabled={submitting}>
								Cancel
							</Button>
						</Dialog.Close>
						<Button type="submit" disabled={!canSubmit}>
							{edit.kind === "create"
								? "Create"
								: edit.kind === "rename"
									? "Rename"
									: "Move"}
						</Button>
					</div>
				</form>
			</Dialog.Content>
		</Dialog.Root>
	);
}
