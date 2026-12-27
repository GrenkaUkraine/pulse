export type PinMode = "unused" | "input" | "output" | "inputPullup";

export interface BoardPin {
	id: string;
	capabilities: string[];
	modes: PinMode[];
	number: number;
	label: string;
	name: string | null;
	mode: PinMode;
}

export interface ProjectSettings {
	name: string;
	boardId: string;
	boardName: string;
	serialBaudRate: number | null;
	defaultSerialBaudRate: number;
	pins: BoardPin[];
}

export const pinModeLabels: Record<PinMode, string> = {
	unused: "Unused",
	input: "Input",
	output: "Output",
	inputPullup: "Input Pull-up",
};
