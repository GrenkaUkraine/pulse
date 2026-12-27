import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { useEffect } from "react";
import { useGraphStore } from "../graph-editor/graph.store";

export function useProjectEvents() {
	useEffect(() => {
		let disposed = false;
		let unlisten: UnlistenFn | undefined;
		void listen("project-opened", () => {
			void useGraphStore.getState().loadGraph(true);
		})
			.then((stop) => {
				if (disposed) stop();
				else unlisten = stop;
			})
			.catch(console.error);
		return () => {
			disposed = true;
			unlisten?.();
		};
	}, []);
}
