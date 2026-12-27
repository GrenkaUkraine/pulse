import { invoke } from "@tauri-apps/api/core";
import type { TaskSnapshot } from "../../shared/types/task.types";

export function startProjectBuild(graphId: string): Promise<TaskSnapshot> {
	return invoke("start_project_build", { graphId });
}

export function startProjectUpload(
	graphId: string,
	port: string,
): Promise<TaskSnapshot> {
	return invoke("start_project_upload", { graphId, port });
}

export function cancelProjectBuild(runId: string): Promise<void> {
	return invoke("cancel_project_build", { runId });
}

export function getBuildState(): Promise<TaskSnapshot | null> {
	return invoke("get_build_state");
}
