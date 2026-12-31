import { invoke } from "@tauri-apps/api/core";
import { message } from "@tauri-apps/plugin-dialog";
import type { GraphSnapshot } from "../graph-editor/graph.api";

interface RecoveryDraft {
	id: string;
	name: string;
	originalPath: string | null;
}

export async function recoverAtStartup(): Promise<GraphSnapshot | undefined> {
	try {
		const draft = await invoke<RecoveryDraft | null>("get_recovery_draft");
		if (!draft) return;
		const project = draft.originalPath
			? `${draft.name}\n${draft.originalPath}`
			: draft.name;
		const choice = await message(
			`Pulse found unsaved changes for:\n\n${project}\n\nRestore them as an unsaved project?`,
			{
				title: "Recover project",
				kind: "warning",
				buttons: { yes: "Restore", no: "Discard", cancel: "Later" },
			},
		);
		if (choice === "Restore")
			return await invoke<GraphSnapshot>("restore_recovery_draft", {
				id: draft.id,
			});
		if (choice === "Discard")
			await invoke("discard_recovery_draft", { id: draft.id });
	} catch (error) {
		console.error("Project recovery failed:", error);
		await message(String(error), {
			title: "Unable to recover project",
			kind: "error",
		}).catch(console.error);
	}
}
