import { MagnifyingGlassIcon } from "@heroicons/react/24/outline";
import { ScrollArea, Select, Text, TextField } from "@radix-ui/themes";
import { useState } from "react";
import PanelContainer from "../../shared/ui/PanelContainer";
import { useGraphStore } from "../graph-editor/graph.store";
import InspectorSection from "../graph-editor/Inspector/shared/InspectorSection";
import PropertyRow from "../graph-editor/Inspector/shared/PropertyRow";
import NodePinControl from "../graph-editor/NodePinControl";
import { useCatalogStore } from "../node-catalog/catalog.store";
import VariableNameInput from "./VariableNameInput";
import { storageLabels, type VariableDefinition } from "./variable.types";

const variableTypes = ["boolean", "int", "float", "string"] as const;

export default function VariableInspector({
	variable,
}: {
	variable: VariableDefinition;
}) {
	const dataTypes = useCatalogStore((state) => state.dataTypes);
	const supportedStorage = dataTypes?.[variable.dataType].supportedStorage;
	const hasSetter = useGraphStore((state) =>
		state.nodes.some(
			(node) =>
				node.data.variableId === variable.id &&
				node.data.typeId.startsWith("variable.set."),
		),
	);
	const mutate = useGraphStore((state) => state.mutate);
	const [query, setQuery] = useState("");
	const search = query.trim().toLowerCase();
	const showName = "name".includes(search);
	const showType = "type".includes(search);
	const showStorage = "storage".includes(search);
	const showValue = "initial value".includes(search);
	function update(patch: {
		name?: string;
		dataType?: VariableDefinition["dataType"];
		storage?: VariableDefinition["storage"];
		initialValue?: VariableDefinition["initialValue"];
	}) {
		return mutate({
			type: "updateVariable",
			variableId: variable.id,
			...patch,
		});
	}
	function changeType(dataType: string) {
		const type = variableTypes.find((type) => type === dataType);
		if (
			type &&
			type !== variable.dataType &&
			dataTypes?.[type].supportedStorage.includes(variable.storage)
		)
			void update({ dataType: type });
	}
	function changeStorage(value: string) {
		const storage = supportedStorage?.find((storage) => storage === value);
		if (
			storage &&
			storage !== variable.storage &&
			(!hasSetter || storage === "variable")
		)
			void update({ storage });
	}
	return (
		<PanelContainer title="Variable" className="min-h-0">
			<TextField.Root
				size="1"
				aria-label="Search variable settings"
				placeholder="Search..."
				value={query}
				onChange={(event) => setQuery(event.target.value)}
			>
				<TextField.Slot>
					<MagnifyingGlassIcon aria-hidden="true" className="size-3.5" />
				</TextField.Slot>
			</TextField.Root>
			<ScrollArea type="auto" scrollbars="vertical" className="min-h-0 flex-1">
				{(showName || showType || showStorage) && (
					<InspectorSection
						title="General"
						defaultOpen
						forceOpen={search !== ""}
					>
						{showName && (
							<PropertyRow title="Name">
								<VariableNameInput
									value={variable.name}
									onCommit={(name) => update({ name })}
								/>
							</PropertyRow>
						)}
						{showType && (
							<PropertyRow title="Type">
								<Select.Root
									size="1"
									value={variable.dataType}
									onValueChange={changeType}
								>
									<Select.Trigger
										aria-label="Variable type"
										className="w-full"
									/>
									<Select.Content>
										{variableTypes.map((type) => (
											<Select.Item
												key={type}
												value={type}
												disabled={
													!dataTypes?.[type].supportedStorage.includes(
														variable.storage,
													)
												}
											>
												{dataTypes?.[type].title ?? type}
											</Select.Item>
										))}
									</Select.Content>
								</Select.Root>
							</PropertyRow>
						)}
						{showStorage && (
							<>
								<PropertyRow title="Storage">
									<Select.Root
										size="1"
										value={variable.storage}
										onValueChange={changeStorage}
									>
										<Select.Trigger
											aria-label="Variable storage"
											className="w-full"
										/>
										<Select.Content>
											{supportedStorage?.map((storage) => (
												<Select.Item
													key={storage}
													value={storage}
													disabled={hasSetter && storage !== "variable"}
												>
													{storageLabels[storage]}
												</Select.Item>
											))}
										</Select.Content>
									</Select.Root>
								</PropertyRow>
								{hasSetter && (
									<Text as="p" size="1" className="text-ui-muted">
										Remove Setter nodes to use read-only storage.
									</Text>
								)}
							</>
						)}
					</InspectorSection>
				)}
				{showValue && (
					<InspectorSection
						title="Parameters"
						defaultOpen
						forceOpen={search !== ""}
					>
						<PropertyRow title="Initial value">
							<div className="flex min-w-0 justify-end [&_.rt-TextFieldRoot]:w-full">
								<NodePinControl
									pin={{
										id: "value",
										title: "Initial value",
										dataType: variable.dataType,
										direction: "input",
									}}
									value={variable.initialValue}
									pinOptions={[]}
									onChange={(initialValue) =>
										typeof initialValue === "object" && "pin" in initialValue
											? Promise.resolve(false)
											: update({ initialValue })
									}
								/>
							</div>
						</PropertyRow>
					</InspectorSection>
				)}
			</ScrollArea>
		</PanelContainer>
	);
}
