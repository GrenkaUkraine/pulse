import { useEffect } from "react";
import { useGraphStore } from "../graph-editor/graph.store";
import { closeApplication } from "./project.actions";
import { watchProjectEvents } from "./project.api";

export function useProjectEvents() {
	useEffect(() => {
		void watchProjectEvents((event) => {
			if (event === "opened") void useGraphStore.getState().loadGraph(true);
			if (event === "closeRequested") void closeApplication();
		}).catch(console.error);
	}, []);
}
