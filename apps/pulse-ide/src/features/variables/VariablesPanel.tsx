import { MagnifyingGlassIcon, PlusIcon } from "@heroicons/react/24/outline";
import { ScrollArea, Text, TextField } from "@radix-ui/themes";
import { useReactFlow, useStoreApi } from "@xyflow/react";
import { useState } from "react";
import PanelContainer from "../../shared/ui/PanelContainer";
import { ToolbarButton } from "../../shared/ui/ToolbarButton";
import { useGraphStore } from "../graph-editor/graph.store";
import VariableListItem from "./VariableListItem";
import type { VariableDefinition, VariableOperation } from "./variable.types";

interface VariablesPanelProps {
	variables: VariableDefinition[];
	onSelect: () => void;
}

export default function VariablesPanel({
	variables,
	onSelect,
}: VariablesPanelProps) {
	const selectedId = useGraphStore((state) => state.selectedVariableId);
	const select = useGraphStore((state) => state.selectVariable);
	const mutate = useGraphStore((state) => state.mutate);
	const pending = useGraphStore((state) => state.pending > 0);
	const ready = useGraphStore(
		(state) =>
			state.status === "ready" && !state.openingProject && !state.transitioning,
	);
	function selectVariable(id: string) {
		select(id);
		onSelect();
	}
	async function createVariable() {
		const existing = useGraphStore.getState().variables;
		let name = "newVariable";
		let index = 2;
		while (existing.some((variable) => variable.name === name))
			name = `newVariable${index++}`;
		const variable: VariableDefinition = {
			id: crypto.randomUUID(),
			name,
			dataType: "int",
			initialValue: { int: "0" },
		};
		if (await mutate({ type: "createVariable", variable })) {
			setQuery("");
			selectVariable(variable.id);
		}
	}
	const { getNodes, getViewport } = useReactFlow();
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
				<ToolbarButton
					icon={PlusIcon}
					size="1"
					aria-label="Create variable"
					title="Create variable"
					disabled={!ready || pending}
					onClick={() => void createVariable()}
				/>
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
						/>
					))}
				</ul>
				{filtered.length === 0 && (
					<p className="py-ui-3 text-center text-xs text-ui-muted">
						{variables.length ? "No variables found" : "No variables yet"}
					</p>
				)}
			</ScrollArea>
			<div className="pt-ui-2 text-[10px] text-ui-muted">
				{filtered.length} {filtered.length === 1 ? "variable" : "variables"}
			</div>
		</PanelContainer>
	);
}
