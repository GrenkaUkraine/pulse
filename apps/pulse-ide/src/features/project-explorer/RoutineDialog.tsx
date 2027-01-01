import {
	Button,
	Dialog,
	Select,
	Switch,
	Text,
	TextField,
} from "@radix-ui/themes";
import { type FormEvent, useState } from "react";
import type { RoutineSignature } from "../graph-editor/graph.api";
import {
	useGraphStore,
	waitForGraphActions,
} from "../graph-editor/graph.store";
import type { ProjectFolder } from "../project/project.types";
import {
	folderDestinations,
	folderSectionLabels,
	routineLabels,
} from "./ProjectFolders";

const root = "section-root";

export default function RoutineDialog({
	routine,
	graphId,
	folders,
	onClose,
	onOpenGraph,
}: {
	routine: RoutineSignature;
	graphId: string;
	folders: readonly ProjectFolder[];
	onClose: () => void;
	onOpenGraph: (id: string) => void;
}) {
	const { section } = routine;
	const kind = routineLabels[section];
	const [name, setName] = useState(routine.name);
	const [processing, setProcessing] = useState(
		routine.eventProcessing?.enabled ?? false,
	);
	const [folder, setFolder] = useState(routine.folderId ?? root);
	const [submitting, setSubmitting] = useState(false);
	const [failed, setFailed] = useState(false);
	const destinations = folderDestinations(folders, section, "");
	async function submit(event: FormEvent<HTMLFormElement>) {
		event.preventDefault();
		if (!name.trim() || submitting) return;
		setSubmitting(true);
		setFailed(false);
		await waitForGraphActions();
		const graph = useGraphStore.getState();
		const current = graph.routines.find(({ id }) => id === routine.id);
		if (graph.graphId !== graphId || !current) {
			setSubmitting(false);
			setFailed(true);
			return;
		}
		const saved = await graph.mutate({
			type: "updateRoutine",
			signature: {
				...current,
				name: name.trim(),
				folderId: folder === root ? null : folder,
				eventProcessing:
					current.eventProcessing || processing
						? {
								enabled: processing,
								payload: current.eventProcessing?.payload ?? current.parameters,
							}
						: undefined,
			},
		});
		setSubmitting(false);
		if (saved) {
			onClose();
			if (processing && !current.eventProcessing?.enabled)
				onOpenGraph(current.id);
		} else setFailed(true);
	}
	return (
		<Dialog.Root
			open
			onOpenChange={(open) => {
				if (!open && !submitting) onClose();
			}}
		>
			<Dialog.Content size="2" maxWidth="500px">
				<Dialog.Title>Edit {kind}</Dialog.Title>
				<Dialog.Description size="2" className="mb-ui-3">
					Change the name or folder.
				</Dialog.Description>
				<form onSubmit={submit} className="flex flex-col gap-ui-3">
					<TextField.Root
						aria-label={`${kind} name`}
						placeholder={`${kind} name`}
						value={name}
						onChange={(event) => setName(event.target.value)}
					/>
					<Select.Root size="1" value={folder} onValueChange={setFolder}>
						<Select.Trigger aria-label={`${kind} folder`} />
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
					{section === "events" && (
						<div className="flex flex-col gap-ui-1">
							<label
								htmlFor="event-processing"
								className="flex items-center justify-between gap-ui-2 text-xs"
							>
								Processing graph
								<Switch
									id="event-processing"
									size="1"
									checked={processing}
									onCheckedChange={setProcessing}
									disabled={submitting}
								/>
							</label>
							<Text size="1" color="gray">
								Use Inputs and Emit to filter or transform the payload.
							</Text>
						</div>
					)}
					{failed && (
						<Text role="alert" size="1" color="red">
							Could not save the {kind.toLowerCase()}. Check its name and
							folder. Disconnect affected pins before changing the event mode.
						</Text>
					)}
					<div className="flex justify-end gap-ui-2">
						<Dialog.Close>
							<Button type="button" variant="soft" disabled={submitting}>
								Cancel
							</Button>
						</Dialog.Close>
						<Button type="submit" disabled={!name.trim() || submitting}>
							Save
						</Button>
					</div>
				</form>
			</Dialog.Content>
		</Dialog.Root>
	);
}
