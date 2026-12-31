import { MagnifyingGlassIcon, PlusIcon } from "@heroicons/react/24/outline";
import { DropdownMenu, ScrollArea, Text, TextField } from "@radix-ui/themes";
import { useReactFlow, useStoreApi } from "@xyflow/react";
import { useState } from "react";
import { useShallow } from "zustand/react/shallow";
import PanelContainer from "../../shared/ui/PanelContainer";
import { ToolbarButton } from "../../shared/ui/ToolbarButton";
import { useGraphStore } from "../graph-editor/graph.store";
import { focusGraphNodes } from "../graph-editor/graph-focus";
import { useCatalogStore } from "../node-catalog/catalog.store";
import VariableListItem from "./VariableListItem";
import VariableReferences from "./VariableReferences";
import {
	storageLabels,
	type VariableDefinition,
	type VariableOperation,
	type VariableStorage,
} from "./variable.types";

interface VariablesPanelProps {
	variables: VariableDefinition[];
	onSelect: () => void;
}

export default function VariablesPanel({
	variables,
	onSelect,
}: VariablesPanelProps) {
	const supportedStorage = useCatalogStore(
		(state) => state.dataTypes?.int.supportedStorage,
	);
	const graphId = useGraphStore((state) => state.graphId);
	const [referenceSearch, setReferenceSearch] = useState<{
		graphId: string;
		variableId: string;
	} | null>(null);
	const referenceVariable =
		referenceSearch?.graphId === graphId
			? variables.find(({ id }) => id === referenceSearch?.variableId)
			: undefined;
	const selectedId = useGraphStore((state) => state.selectedVariableId);
	const select = useGraphStore((state) => state.selectVariable);
	const mutate = useGraphStore((state) => state.mutate);
	const pending = useGraphStore((state) => state.pending > 0);
	const referencedVariables = useGraphStore(
		useShallow(
			(state) =>
				new Set(
					state.nodes.flatMap(({ data }) =>
						data.variableId ? [data.variableId] : [],
					),
				),
		),
	);

	const ready = useGraphStore(
		(state) =>
			state.status === "ready" && !state.openingProject && !state.transitioning,
	);
	function selectVariable(id: string) {
		select(id);
		onSelect();
	}
	async function createVariable(storage: VariableStorage) {
		const existing = useGraphStore.getState().variables;
		let name = "newVariable";
		let index = 2;
		while (existing.some((variable) => variable.name === name))
			name = `newVariable${index++}`;
		const variable: VariableDefinition = {
			id: crypto.randomUUID(),
			name,
			dataType: "int",
			storage,
			initialValue: { int: "0" },
		};
		if (await mutate({ type: "createVariable", variable })) {
			setQuery("");
			selectVariable(variable.id);
		}
	}
	const { fitView, getNodes, getViewport } = useReactFlow();
	function findReferences(variableId: string) {
		const state = useGraphStore.getState();
		if (!state.graphId || state.graphId !== graphId) return;
		const ids = state.nodes
			.filter(({ data }) => data.variableId === variableId)
			.map(({ id }) => id);
		if (!ids.length) return;
		setReferenceSearch({ graphId: state.graphId, variableId });
		focusGraphNodes(ids, fitView);
	}
	const store = useStoreApi();
	function addNode(variable: VariableDefinition, operation: VariableOperation) {
		const { width, height } = store.getState();
		if (!ready || width <= 0 || height <= 0) return;
		const viewport = getViewport();
		const position = {
			x: (width / 2 - viewport.x) / viewport.zoom - 100,
			y: (height / 2 - viewport.y) / viewport.zoom - 40,
		};
		const nodes = getNodes();
		while (
			nodes.some(
				(node) =>
					Math.abs(node.position.x - position.x) < 24 &&
					Math.abs(node.position.y - position.y) < 24,
			)
		) {
			position.x += 32;
			position.y += 32;
		}
		void mutate({
			type: "createVariableNode",
			variableId: variable.id,
			operation,
			position,
		});
	}
	const [query, setQuery] = useState("");
	const search = query.trim().toLowerCase();
	const filtered = variables.filter((variable) =>
		variable.name.toLowerCase().includes(search),
	);
	return (
		<PanelContainer className="min-h-0 min-w-0">
			<div className="flex items-center justify-between gap-ui-2">
				<Text size="2" weight="bold">
					Variables
				</Text>
				<DropdownMenu.Root>
					<DropdownMenu.Trigger
						disabled={!ready || pending || !supportedStorage?.length}
					>
						<ToolbarButton
							icon={PlusIcon}
							size="1"
							aria-label="Create variable"
							title="Create variable"
						/>
					</DropdownMenu.Trigger>
					<DropdownMenu.Content size="1" align="end">
						{supportedStorage?.map((storage) => (
							<DropdownMenu.Item
								key={storage}
								onSelect={() => void createVariable(storage)}
							>
								{storageLabels[storage]}
							</DropdownMenu.Item>
						))}
					</DropdownMenu.Content>
				</DropdownMenu.Root>
			</div>

			<TextField.Root
				size="1"
				placeholder="Search variables..."
				aria-label="Search variables"
				value={query}
				onChange={(event) => setQuery(event.target.value)}
			>
				<TextField.Slot>
					<MagnifyingGlassIcon aria-hidden="true" className="size-3.5" />
				</TextField.Slot>
			</TextField.Root>
			<ScrollArea type="auto" scrollbars="vertical" className="min-h-0 flex-1">
				<ul aria-label="Project variables" className="flex flex-col gap-ui-1">
					{filtered.map((variable) => (
						<VariableListItem
							key={variable.id}
							variable={variable}
							selected={selectedId === variable.id}
							onSelect={() => selectVariable(variable.id)}
							onDelete={() =>
								void mutate({ type: "deleteVariable", variableId: variable.id })
							}
							onAddNode={(operation) => addNode(variable, operation)}
							onFindReferences={
								ready && referencedVariables.has(variable.id)
									? () => findReferences(variable.id)
									: undefined
							}
						/>
					))}
				</ul>
				{filtered.length === 0 && (
					<p className="py-ui-3 text-center text-xs text-ui-muted">
						{variables.length ? "No variables found" : "No variables yet"}
					</p>
				)}
			</ScrollArea>
			{referenceVariable && (
				<VariableReferences
					variable={referenceVariable}
					onClose={() => setReferenceSearch(null)}
				/>
			)}
			<div className="pt-ui-2 text-[10px] text-ui-muted">
				{filtered.length} {filtered.length === 1 ? "variable" : "variables"}
			</div>
		</PanelContainer>
	);
}
