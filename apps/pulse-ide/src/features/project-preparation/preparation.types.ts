export type PreparationStatus =
	| "running"
	| "cancelling"
	| "ready"
	| "failed"
	| "cancelled";

export interface PreparationSnapshot {
	runId: string;
	graphId: string;
	projectPath: string;
	projectName: string;
	sequence: number;
	generation: number;
	status: PreparationStatus;
	stage: string;
	message: string;
	logs: string[];
}
