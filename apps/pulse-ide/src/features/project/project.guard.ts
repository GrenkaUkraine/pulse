import { message } from "@tauri-apps/plugin-dialog";
import { flushGraphChanges, useGraphStore } from "../graph-editor/graph.store";
import { blurActiveInput } from "./project.inputs";

let active = false;

export async function withProjectGuard(
	action: () => Promise<unknown>,
): Promise<boolean> {
	const { saving, openingProject, transitioning } = useGraphStore.getState();
	if (active || saving || openingProject || transitioning) return false;
	active = true;
	try {
		blurActiveInput();
		const committed = flushGraphChanges();
		useGraphStore.setState({ transitioning: true });
		if (!(await committed)) return false;
		const state = useGraphStore.getState();
		if (state.dirty) {
			const result = await message(
				`Save changes to "${state.project?.name ?? "Untitled"}"?`,
				{
					title: "Unsaved changes",
					kind: "warning",
					buttons: { yes: "Save", no: "Discard", cancel: "Cancel" },
				},
			);
			if (result === "Save") {
				if (!(await useGraphStore.getState().saveProject())) return false;
			} else if (result !== "Discard") return false;
		}
		return (await action()) !== false;
	} catch (error) {
		console.error("Project action cancelled:", error);
		await message(String(error), {
			title: "Unable to complete project action",
			kind: "error",
		}).catch(console.error);
		return false;
	} finally {
		useGraphStore.setState({ transitioning: false });
		active = false;
	}
}
