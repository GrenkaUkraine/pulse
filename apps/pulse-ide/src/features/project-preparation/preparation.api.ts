import { invoke } from "@tauri-apps/api/core";
import type { TaskSnapshot } from "../../shared/types/task.types";

export function openProjectPreparationWindow(): Promise<void> {
	return invoke("open_project_preparation_window");
}

export function startProjectPreparation(retry = false): Promise<TaskSnapshot> {
	return invoke("start_project_preparation", { retry });
}

export function cancelProjectPreparation(runId: string): Promise<void> {
	return invoke("cancel_project_preparation", { runId });
}
