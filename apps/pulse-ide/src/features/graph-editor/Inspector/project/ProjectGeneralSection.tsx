import type { ProjectSettings } from "../../../project/project.types";
import { useGraphStore } from "../../graph.store";
import InspectorSection from "../shared/InspectorSection";
import LabelInput from "../shared/LabelInput";
import PropertyRow from "../shared/PropertyRow";

export default function ProjectGeneralSection({
	project,
	search,
}: {
	project: ProjectSettings;
	search: string;
}) {
	const mutate = useGraphStore((state) => state.mutate);
	const showName = ["general", "name", project.name.toLowerCase()].some(
		(value) => value.includes(search),
	);
	const showBoard = ["general", "board", project.boardName.toLowerCase()].some(
		(value) => value.includes(search),
	);
	if (!showName && !showBoard) return null;
	return (
		<InspectorSection title="General" defaultOpen forceOpen={search !== ""}>
			{showName && (
				<PropertyRow title="Name">
					<LabelInput
						value={project.name}
						onCommit={(name) => {
							return name.trim()
								? mutate({ type: "setProjectName", name })
								: Promise.resolve(false);
						}}
					/>
				</PropertyRow>
			)}
			{showBoard && (
				<PropertyRow title="Board">
					<span className="text-xs">{project.boardName}</span>
				</PropertyRow>
			)}
		</InspectorSection>
	);
}
