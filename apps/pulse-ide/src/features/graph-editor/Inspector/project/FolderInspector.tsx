import { Text } from "@radix-ui/themes";
import { useState } from "react";
import PanelContainer from "../../../../shared/ui/PanelContainer";
import type { ProjectFolder } from "../../../project/project.types";
import type { GraphAction } from "../../graph.api";
import { useGraphStore, waitForGraphActions } from "../../graph.store";
import ProjectItemFields from "./ProjectItemFields";

export default function FolderInspector({ folder }: { folder: ProjectFolder }) {
	const graphId = useGraphStore((state) => state.graphId);
	const [failed, setFailed] = useState(false);

	async function edit(action: GraphAction) {
		setFailed(false);
		await waitForGraphActions();
		const graph = useGraphStore.getState();
		if (
			graph.graphId !== graphId ||
			!graph.project?.folders.some(({ id }) => id === folder.id)
		)
			return false;
		const saved = await graph.mutate(action);
		setFailed(!saved);
		return saved;
	}

	return (
		<PanelContainer title={folder.name}>
			<ProjectItemFields
				name={folder.name}
				section={folder.section}
				location={folder.parentId}
				excludedFolder={folder.id}
				onRename={(name) =>
					edit({ type: "renameProjectFolder", id: folder.id, name })
				}
				onMove={(parentId) =>
					void edit({ type: "moveProjectFolder", id: folder.id, parentId })
				}
			/>
			{failed && (
				<Text role="alert" color="red" size="1">
					Folder names must be unique in their destination.
				</Text>
			)}
		</PanelContainer>
	);
}
