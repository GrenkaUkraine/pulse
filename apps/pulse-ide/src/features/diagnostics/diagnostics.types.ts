export interface GraphDiagnostic {
	code: string;
	message: string;
	nodeIds: string[];
	portId: string | null;
}
