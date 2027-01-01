import { Text } from "@radix-ui/themes";
import PanelContainer from "../../../shared/ui/PanelContainer";
import VariableInspector from "../../variables/VariableInspector";
import { selectActiveRoutine, useGraphStore } from "../graph.store";
import NodeInspector from "./node/NodeInspector";
import FolderInspector from "./project/FolderInspector";
import ProjectInspector from "./project/ProjectInspector";
import RoutineInspector from "./RoutineInspector";

export default function Inspector() {
	const projectItem = useGraphStore((state) => state.selectedProjectItem);
	const folders = useGraphStore((state) => state.project?.folders);
	const routine = useGraphStore(selectActiveRoutine);
	const routines = useGraphStore((state) => state.routines);
	const nodes = useGraphStore((state) => state.nodes);
	const variable = useGraphStore((state) =>
		state.variables.find(
			(variable) => variable.id === state.selectedVariableId,
		),
	);
	if (projectItem?.kind === "folder") {
		const folder = folders?.find(({ id }) => id === projectItem.id);
		if (folder) return <FolderInspector key={folder.id} folder={folder} />;
	}
	if (projectItem?.kind === "routine") {
		const selected = routines.find(({ id }) => id === projectItem.id);
		if (selected)
			return <RoutineInspector key={selected.id} routine={selected} />;
	}
	if (variable)
		return <VariableInspector key={variable.id} variable={variable} />;
	const selected = nodes.filter((node) => node.selected);
	if (selected.length === 0)
		return routine ? (
			<RoutineInspector key={routine.id} routine={routine} />
		) : (
			<ProjectInspector />
		);
	if (selected.length === 1) {
		const node = selected[0];
		const inputOwner = routines.find(
			(item) => node.data.typeId === `routine.inputs.${item.id}`,
		);
		const event = routines.find(
			(item) => node.data.typeId === `routine.on.${item.id}`,
		);
		if (event)
			return <RoutineInspector key={node.id} routine={event} boundary="on" />;
		if (routine && node.data.typeId === `routine.emit.${routine.id}`)
			return (
				<RoutineInspector key={node.id} routine={routine} boundary="emit" />
			);
		if (inputOwner)
			return (
				<RoutineInspector
					key={node.id}
					routine={inputOwner}
					boundary="inputs"
				/>
			);
		if (routine && node.data.typeId === `routine.return.${routine.id}`)
			return (
				<RoutineInspector key={node.id} routine={routine} boundary="return" />
			);
		return <NodeInspector key={node.id} node={node} />;
	}
	return (
		<PanelContainer title="Inspector">
			<Text size="1" className="text-ui-muted">
				{selected.length} nodes selected
			</Text>
		</PanelContainer>
	);
}
