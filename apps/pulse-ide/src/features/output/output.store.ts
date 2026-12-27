import { create } from "zustand";

export type OutputTab = "build" | "serial-monitor" | "errors";

interface OutputState {
	open: boolean;
	activeTab: OutputTab;
	show: (tab: OutputTab) => void;
	toggle: (tab: OutputTab) => void;
}

export const useOutputStore = create<OutputState>((set) => ({
	open: true,
	activeTab: "build",
	show: (activeTab) => set({ open: true, activeTab }),
	toggle: (activeTab) =>
		set((state) => ({
			open: state.activeTab === activeTab ? !state.open : true,
			activeTab,
		})),
}));
