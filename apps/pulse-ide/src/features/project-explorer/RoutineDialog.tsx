import {
	ArrowDownIcon,
	ArrowUpIcon,
	PlusIcon,
	XMarkIcon,
} from "@heroicons/react/24/outline";
import { Button, Dialog, Select, Text, TextField } from "@radix-ui/themes";
import { type FormEvent, useState } from "react";
import { ToolbarButton } from "../../shared/ui/ToolbarButton";
import type {
	RoutineDataType,
	RoutineParameter,
	RoutineSignature,
} from "../graph-editor/graph.api";
import { useGraphStore } from "../graph-editor/graph.store";
import { useCatalogStore } from "../node-catalog/catalog.store";
import type { ProjectFolder } from "../project/project.types";
import {
	folderDestinations,
	folderSectionLabels,
	routineLabels,
} from "./ProjectFolders";

const dataTypes = ["boolean", "int", "float", "string"] as const;
const root = "section-root";

function TypeSelect({
	value,
	label,
	onChange,
	allowNone = false,
}: {
	value: RoutineDataType | null;
	label: string;
	onChange: (type: RoutineDataType | null) => void;
	allowNone?: boolean;
}) {
	const definitions = useCatalogStore((state) => state.dataTypes);
	return (
		<Select.Root
			size="1"
			value={value ?? "none"}
			onValueChange={(next) => {
				if (allowNone && next === "none") {
					onChange(null);
					return;
				}
				const type = dataTypes.find((type) => type === next);
				if (type) onChange(type);
			}}
		>
			<Select.Trigger aria-label={label} />
			<Select.Content>
				{allowNone && <Select.Item value="none">None</Select.Item>}
				{dataTypes.map((type) => (
					<Select.Item key={type} value={type}>
						{definitions?.[type].title ?? type}
					</Select.Item>
				))}
			</Select.Content>
		</Select.Root>
	);
}

export default function RoutineDialog({
	routine,
	graphId,
	folders,
	onClose,
}: {
	routine: RoutineSignature;
	graphId: string;
	folders: readonly ProjectFolder[];
	onClose: () => void;
}) {
	const { section } = routine;
	const isEvent = section === "events";
	const kind = routineLabels[section];
	const [name, setName] = useState(routine.name);
	const [parameters, setParameters] = useState<RoutineParameter[]>(
		routine.parameters,
	);
	const [returnType, setReturnType] = useState(routine.returnType);
	const [folder, setFolder] = useState(routine.folderId ?? root);
	const [submitting, setSubmitting] = useState(false);
	const [failed, setFailed] = useState(false);
	const names = parameters.map((parameter) => parameter.name.trim());
	const valid =
		name.trim() && names.every(Boolean) && new Set(names).size === names.length;
	const destinations = folderDestinations(folders, section, "");
	function patchParameter(id: string, patch: Partial<RoutineParameter>) {
		setParameters((current) =>
			current.map((parameter) =>
				parameter.id === id ? { ...parameter, ...patch } : parameter,
			),
		);
	}
	function reorder(index: number, offset: number) {
		setParameters((current) => {
			const next = [...current];
			const target = index + offset;
			[next[index], next[target]] = [next[target], next[index]];
			return next;
		});
	}
	async function submit(event: FormEvent<HTMLFormElement>) {
		event.preventDefault();
		const graph = useGraphStore.getState();
		if (!valid || submitting || graph.graphId !== graphId) return;
		setSubmitting(true);
		setFailed(false);
		const saved = await graph.mutate({
			type: "updateRoutine",
			signature: {
				...routine,
				name: name.trim(),
				parameters,
				returnType: isEvent ? null : returnType,
				folderId: folder === root ? null : folder,
			},
		});
		setSubmitting(false);
		if (saved) {
			onClose();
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
					{isEvent
						? "Define the parameters passed to this event."
						: "Define the inputs and result of this value function."}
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
					<div className="flex items-center justify-between">
						<Text size="2" weight="medium">
							{isEvent ? "Parameters" : "Inputs"}
						</Text>
						<ToolbarButton
							type="button"
							icon={PlusIcon}
							aria-label="Add input"
							size="1"
							onClick={() =>
								setParameters((current) => [
									...current,
									{ id: crypto.randomUUID(), name: "", dataType: "int" },
								])
							}
						/>
					</div>
					<div className="flex max-h-48 flex-col gap-ui-2 overflow-y-auto">
						{parameters.map((parameter, index) => (
							<div
								key={parameter.id}
								className="flex min-w-0 items-center gap-ui-1"
							>
								<TextField.Root
									size="1"
									className="min-w-0 flex-1"
									aria-label={`Input ${index + 1} name`}
									placeholder="Input name"
									value={parameter.name}
									onChange={(event) =>
										patchParameter(parameter.id, { name: event.target.value })
									}
								/>
								<TypeSelect
									value={parameter.dataType}
									label={`Input ${index + 1} type`}
									onChange={(dataType) => {
										if (dataType) patchParameter(parameter.id, { dataType });
									}}
								/>
								<ToolbarButton
									type="button"
									icon={ArrowUpIcon}
									aria-label="Move input up"
									size="1"
									disabled={index === 0}
									onClick={() => reorder(index, -1)}
								/>
								<ToolbarButton
									type="button"
									icon={ArrowDownIcon}
									aria-label="Move input down"
									size="1"
									disabled={index === parameters.length - 1}
									onClick={() => reorder(index, 1)}
								/>
								<ToolbarButton
									type="button"
									icon={XMarkIcon}
									aria-label="Remove input"
									size="1"
									onClick={() =>
										setParameters((current) =>
											current.filter(({ id }) => id !== parameter.id),
										)
									}
								/>
							</div>
						))}
					</div>
					{!isEvent && (
						<div className="flex items-center justify-between">
							<Text size="2" weight="medium">
								Result
							</Text>
							<TypeSelect
								value={returnType}
								label="Result type"
								allowNone
								onChange={setReturnType}
							/>
						</div>
					)}
					{failed && (
						<Text role="alert" size="1" color="red">
							Could not save the {kind.toLowerCase()}. Check its name and
							disconnect ports before removing them or changing their types.
						</Text>
					)}
					<div className="flex justify-end gap-ui-2">
						<Dialog.Close>
							<Button type="button" variant="soft" disabled={submitting}>
								Cancel
							</Button>
						</Dialog.Close>
						<Button type="submit" disabled={!valid || submitting}>
							Save
						</Button>
					</div>
				</form>
			</Dialog.Content>
		</Dialog.Root>
	);
}
