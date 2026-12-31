export interface GraphDiagnostic {
	graphId: string;
	code: string;
	message: string;
	nodeIds: string[];
	portId: string | null;
}
