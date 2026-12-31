import { Checkbox, Select } from "@radix-ui/themes";
import { useGraphStore } from "../../../graph.store";
import type { PulseNodeType } from "../../../PulseNode";
import InspectorSection from "../../shared/InspectorSection";
import LabelInput from "../../shared/LabelInput";
import PropertyRow from "../../shared/PropertyRow";

interface GeneralSectionProps {
	node: PulseNodeType;
	showLabel: boolean;
	showEnabled: boolean;
	showVariable: boolean;
	forceOpen: boolean;
}
export default function GeneralSection({
	node,
	showLabel,
	showEnabled,
	showVariable,
	forceOpen,
}: GeneralSectionProps) {
	const mutate = useGraphStore((state) => state.mutate);
	const variables = useGraphStore((state) => state.variables);
	const currentVariable = showVariable
		? variables.find(({ id }) => id === node.data.variableId)
		: undefined;
	const setter = node.data.typeId.startsWith("variable.set.");
	const compatible = currentVariable
		? variables.filter(
				(variable) =>
					variable.dataType === currentVariable.dataType &&
					(!setter || variable.storage === "variable"),
			)
		: [];

	return (
		<InspectorSection title="General" defaultOpen forceOpen={forceOpen}>
			{showLabel && (
				<PropertyRow title="Label">
					<LabelInput
						key={node.id}
						value={node.data.title}
						onCommit={(label) =>
							mutate({ type: "setLabel", nodeId: node.id, label })
						}
					/>
				</PropertyRow>
			)}
			{currentVariable && (
				<PropertyRow title="Variable">
					<Select.Root
						size="1"
						value={currentVariable.id}
						disabled={compatible.length < 2}
						onValueChange={(variableId) => {
							if (variableId !== currentVariable.id)
								void mutate({
									type: "rebindVariableNode",
									nodeId: node.id,
									variableId,
								});
						}}
					>
						<Select.Trigger
							aria-label="Referenced variable"
							className="w-full"
						/>
						<Select.Content>
							{compatible.map((variable) => (
								<Select.Item key={variable.id} value={variable.id}>
									{variable.name}
								</Select.Item>
							))}
						</Select.Content>
					</Select.Root>
				</PropertyRow>
			)}
			{showEnabled && (
				<PropertyRow title="Enabled">
					<div className="flex justify-end">
						<Checkbox
							aria-label="Enabled"
							checked={node.data.enabled}
							onCheckedChange={(checked) =>
								void mutate({
									type: "setEnabled",
									nodeId: node.id,
									enabled: checked === true,
								})
							}
						/>
					</div>
				</PropertyRow>
			)}
		</InspectorSection>
	);
}
