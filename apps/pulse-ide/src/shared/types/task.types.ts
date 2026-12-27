export type TaskKind = "preparation" | "build" | "upload";
export type TaskStatus =
	| "running"
	| "cancelling"
	| "ready"
	| "failed"
	| "cancelled";

export interface TaskSnapshot {
	runId: string;
	kind: TaskKind;
	graphId: string;
	projectPath: string;
	projectName: string;
	uploadPort: string | null;
	sequence: number;
	generation: number;
	status: TaskStatus;
	stage: string;
	message: string;
	logs: string[];
}

export function isTaskRunning(snapshot: TaskSnapshot | null): boolean {
	return snapshot?.status === "running" || snapshot?.status === "cancelling";
}
