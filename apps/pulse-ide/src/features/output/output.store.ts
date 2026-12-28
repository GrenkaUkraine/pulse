import { create } from "zustand";

export type OutputTool = "run" | "serial-monitor" | "errors";

interface OutputState {
	open: boolean;
	activeTool: OutputTool;
	show: (tool: OutputTool) => void;
	toggle: (tool: OutputTool) => void;
}

export const useOutputStore = create<OutputState>((set) => ({
	open: true,
	activeTool: "run",
	show: (activeTool) => set({ open: true, activeTool }),
	toggle: (activeTool) =>
		set((state) => ({
			open: state.activeTool === activeTool ? !state.open : true,
			activeTool,
		})),
}));
