export interface SerialMonitorSnapshot {
	sequence: number;
	sessionId: string | null;
	graphId: string | null;
	port: string | null;
	baudRate: number | null;
	status: "disconnected" | "connecting" | "connected";
	text: string;
	error: string | null;
}

export type LineEnding = "none" | "lf" | "cr" | "crlf";
