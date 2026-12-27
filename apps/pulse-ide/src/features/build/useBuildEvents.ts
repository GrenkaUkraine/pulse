import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { useEffect } from "react";
import type { TaskSnapshot } from "../../shared/types/task.types";
import { getBuildState } from "./build.api";
import { useBuildStore } from "./build.store";

export function useBuildEvents() {
	useEffect(() => {
		let disposed = false;
		let unlisten: UnlistenFn | undefined;
		async function connect() {
			const stop = await listen<TaskSnapshot>("build-updated", (event) => {
				if (!disposed) useBuildStore.getState().accept(event.payload);
			});
			if (disposed) {
				stop();
				return;
			}
			unlisten = stop;
			const snapshot = await getBuildState();
			if (!disposed && snapshot) useBuildStore.getState().accept(snapshot);
		}
		void connect().catch(console.error);
		return () => {
			disposed = true;
			unlisten?.();
		};
	}, []);
}
