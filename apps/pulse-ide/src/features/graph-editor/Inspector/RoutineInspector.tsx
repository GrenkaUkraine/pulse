import {
	ArrowDownIcon,
	ArrowUpIcon,
	PlusIcon,
	XMarkIcon,
} from "@heroicons/react/24/outline";
import { ScrollArea, Select, Switch, Text, TextField } from "@radix-ui/themes";
import { useState } from "react";
import PanelContainer from "../../../shared/ui/PanelContainer";
import { ToolbarButton } from "../../../shared/ui/ToolbarButton";
import { useCatalogStore } from "../../node-catalog/catalog.store";
import { useEditableField } from "../../project/useEditableField";
import type {
	RoutineDataType,
	RoutineParameter,
	RoutineSignature,
} from "../graph.api";
import { useGraphStore, waitForGraphActions } from "../graph.store";
import ProjectItemFields from "./project/ProjectItemFields";
import InspectorSection from "./shared/InspectorSection";

const dataTypes = [
	"boolean",
	"int",
	"float",
	"string",
] as const satisfies readonly RoutineDataType[];
type RoutinePinList = "parameters" | "outputs" | "payload";

export default function RoutineInspector({
	routine,
	boundary,
}: {
	routine: RoutineSignature;
	boundary?: "inputs" | "return" | "on" | "emit";
}) {
	const graphId = useGraphStore((state) => state.graphId);
	const [failed, setFailed] = useState(false);
	const isEvent = routine.section === "events";
	const processed = routine.eventProcessing?.enabled === true;
	const boundaryTitle = {
		inputs: "Inputs",
		return: "Return",
		on: `On ${routine.name}`,
		emit: "Emit",
	};

	async function editSignature(
		edit: (current: RoutineSignature) => RoutineSignature,
	) {
		setFailed(false);
		do {
			await waitForGraphActions();
		} while (useGraphStore.getState().pending > 0);
		const store = useGraphStore.getState();
		const current = store.routines.find(({ id }) => id === routine.id);
		if (!current || store.graphId !== graphId) return false;
		const saved = await store.mutate({
			type: "updateRoutine",
			signature: edit(current),
		});
		setFailed(!saved);
		return saved;
	}

	function editPins(
		list: RoutinePinList,
		edit: (pins: RoutineParameter[]) => RoutineParameter[],
	) {
		return editSignature((current) => {
			if (list !== "payload")
				return { ...current, [list]: edit(current[list]) };
			const processing = current.eventProcessing;
			return processing?.enabled
				? {
						...current,
						eventProcessing: {
							...processing,
							payload: edit(processing.payload),
						},
					}
				: current;
		});
	}

	return (
		<PanelContainer
			title={boundary ? boundaryTitle[boundary] : routine.name}
			className="min-h-0"
		>
			<ScrollArea type="auto" scrollbars="vertical" className="min-h-0 flex-1">
				{!boundary && (
					<ProjectItemFields
						name={routine.name}
						section={routine.section}
						location={routine.folderId}
						onRename={(name) =>
							editSignature((current) => ({ ...current, name }))
						}
						onMove={(folderId) =>
							void editSignature((current) => ({ ...current, folderId }))
						}
					/>
				)}
				{!boundary && isEvent && (
					<label
						htmlFor="routine-processing"
						className="flex items-center justify-between gap-ui-2 py-ui-2 text-xs"
					>
						Processing graph
						<Switch
							id="routine-processing"
							size="1"
							checked={processed}
							onCheckedChange={(enabled) =>
								void editSignature((current) => ({
									...current,
									eventProcessing: {
										enabled,
										payload:
											current.eventProcessing?.payload ?? current.parameters,
									},
								}))
							}
						/>
					</label>
				)}
				{!boundary && !isEvent && (
					<label
						htmlFor="routine-execution"
						className="flex items-center justify-between gap-ui-2 py-ui-2 text-xs"
					>
						Execution ports
						<Switch
							id="routine-execution"
							size="1"
							checked={routine.execution}
							onCheckedChange={(execution) =>
								void editSignature((current) => ({ ...current, execution }))
							}
						/>
					</label>
				)}
				{(!boundary ||
					boundary === "inputs" ||
					(boundary === "on" && !processed)) && (
					<PinList
						label="Inputs"
						pins={routine.parameters}
						onEdit={(edit) => editPins("parameters", edit)}
					/>
				)}
				{(!boundary || boundary === "return") && !isEvent && (
					<PinList
						label="Outputs"
						pins={routine.outputs}
						onEdit={(edit) => editPins("outputs", edit)}
					/>
				)}
				{routine.eventProcessing?.enabled &&
					(!boundary || boundary === "on" || boundary === "emit") && (
						<PinList
							label="Payload"
							pins={routine.eventProcessing.payload}
							onEdit={(edit) => editPins("payload", edit)}
						/>
					)}
				{failed && (
					<Text role="alert" color="red" size="1">
						Check for duplicate names or disconnect affected wires before
						changing ports or modes.
					</Text>
				)}
			</ScrollArea>
		</PanelContainer>
	);
}

function PinList({
	label,
	pins,
	onEdit,
}: {
	label: "Inputs" | "Outputs" | "Payload";
	pins: RoutineParameter[];
	onEdit: (
		edit: (pins: RoutineParameter[]) => RoutineParameter[],
	) => Promise<boolean>;
}) {
	const kind = { Inputs: "input", Outputs: "output", Payload: "payload" }[
		label
	];

	function add() {
		void onEdit((current) => {
			let index = 1;
			while (current.some((pin) => pin.name === `${kind}_${index}`)) index++;
			return [
				...current,
				{ id: crypto.randomUUID(), name: `${kind}_${index}`, dataType: "int" },
			];
		});
	}

	function move(id: string, offset: number) {
		void onEdit((current) => {
			const index = current.findIndex((pin) => pin.id === id);
			const target = index + offset;
			if (index < 0 || target < 0 || target >= current.length) return current;
			const next = [...current];
			[next[index], next[target]] = [next[target], next[index]];
			return next;
		});
	}

	return (
		<InspectorSection title={label} count={pins.length} defaultOpen>
			{pins.map((pin, index) => (
				<PinRow
					key={pin.id}
					pin={pin}
					disabledUp={index === 0}
					disabledDown={index === pins.length - 1}
					onMove={(offset) => move(pin.id, offset)}
					onRemove={() =>
						void onEdit((current) => current.filter(({ id }) => id !== pin.id))
					}
					onEdit={(patch) =>
						onEdit((current) =>
							current.map((item) =>
								item.id === pin.id ? { ...item, ...patch } : item,
							),
						)
					}
				/>
			))}
			<ToolbarButton
				type="button"
				size="1"
				icon={PlusIcon}
				aria-label={`Add ${kind}`}
				title={`Add ${kind}`}
				onClick={add}
			/>
		</InspectorSection>
	);
}

function PinRow({
	pin,
	onEdit,
	onMove,
	onRemove,
	disabledUp,
	disabledDown,
}: {
	pin: RoutineParameter;
	onEdit: (
		patch: Partial<Pick<RoutineParameter, "name" | "dataType">>,
	) => Promise<boolean>;
	onMove: (offset: number) => void;
	onRemove: () => void;
	disabledUp: boolean;
	disabledDown: boolean;
}) {
	const definitions = useCatalogStore((state) => state.dataTypes);
	const nameField = useEditableField({
		value: pin.name,
		parse: (value) => value.trim() || undefined,
		onCommit: (name) => onEdit({ name }),
	});
	return (
		<div className="flex flex-col gap-ui-1">
			<TextField.Root
				size="1"
				aria-label={`Name of ${pin.name}`}
				{...nameField}
			/>
			<div className="flex min-w-0 items-center gap-ui-1">
				<div className="min-w-0 flex-1">
					<Select.Root
						size="1"
						value={pin.dataType}
						onValueChange={(value) => {
							const dataType = dataTypes.find((type) => type === value);
							if (dataType) void onEdit({ dataType });
						}}
					>
						<Select.Trigger aria-label={`Type of ${pin.name}`} />
						<Select.Content>
							{dataTypes.map((type) => (
								<Select.Item key={type} value={type}>
									{definitions?.[type].title ?? type}
								</Select.Item>
							))}
						</Select.Content>
					</Select.Root>
				</div>
				<ToolbarButton
					type="button"
					size="1"
					icon={ArrowUpIcon}
					aria-label={`Move ${pin.name} up`}
					disabled={disabledUp}
					onClick={() => onMove(-1)}
				/>
				<ToolbarButton
					type="button"
					size="1"
					icon={ArrowDownIcon}
					aria-label={`Move ${pin.name} down`}
					disabled={disabledDown}
					onClick={() => onMove(1)}
				/>
				<ToolbarButton
					type="button"
					size="1"
					icon={XMarkIcon}
					aria-label={`Remove ${pin.name}`}
					onClick={onRemove}
				/>
			</div>
		</div>
	);
}
