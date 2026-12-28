import { MagnifyingGlassIcon } from "@heroicons/react/24/outline";
import { ScrollArea, Select, TextField } from "@radix-ui/themes";
import { useState } from "react";
import PanelContainer from "../../shared/ui/PanelContainer";
import { useGraphStore } from "../graph-editor/graph.store";
import InspectorSection from "../graph-editor/Inspector/shared/InspectorSection";
import PropertyRow from "../graph-editor/Inspector/shared/PropertyRow";
import NodePinControl from "../graph-editor/NodePinControl";
import VariableNameInput from "./VariableNameInput";
import type { VariableDefinition } from "./variable.types";

export default function VariableInspector({
	variable,
}: {
	variable: VariableDefinition;
}) {
	const mutate = useGraphStore((state) => state.mutate);
	const [query, setQuery] = useState("");
	const search = query.trim().toLowerCase();
	const showName = "name".includes(search);
	const showType = "type".includes(search);
	const showValue = "initial value".includes(search);
	function update(patch: {
		name?: string;
		dataType?: VariableDefinition["dataType"];
		initialValue?: VariableDefinition["initialValue"];
	}) {
		return mutate({
			type: "updateVariable",
			variableId: variable.id,
			...patch,
		});
	}
	function changeType(dataType: string) {
		if (
			dataType !== variable.dataType &&
			(dataType === "boolean" ||
				dataType === "int" ||
				dataType === "float" ||
				dataType === "string")
		)
			void update({ dataType });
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
				{(showName || showType) && (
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
										<Select.Item value="boolean">Boolean</Select.Item>
										<Select.Item value="int">Integer</Select.Item>
										<Select.Item value="float">Float</Select.Item>
										<Select.Item value="string">String</Select.Item>
									</Select.Content>
								</Select.Root>
							</PropertyRow>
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
									onChange={(initialValue) => {
										if (
											variable.dataType === "boolean" &&
											typeof initialValue === "boolean"
										)
											void update({ initialValue });
										if (
											(variable.dataType === "int" ||
												variable.dataType === "float") &&
											typeof initialValue === "number"
										)
											void update({ initialValue });
										if (
											variable.dataType === "string" &&
											typeof initialValue === "string"
										)
											void update({ initialValue });
									}}
								/>
							</div>
						</PropertyRow>
					</InspectorSection>
				)}
			</ScrollArea>
		</PanelContainer>
	);
}
