import { useEffect } from "react";
import { useGraphStore } from "../graph-editor/graph.store";
import { closeApplication } from "./project.actions";
import { watchProjectEvents } from "./project.api";

export function useProjectEvents() {
	useEffect(() => {
		const subscription = watchProjectEvents((event) => {
			if (event === "opened" || event === "contentsChanged")
				void useGraphStore.getState().loadGraph(true);
			if (event === "closeRequested") void closeApplication();
		});
		void subscription.ready.catch(console.error);
		return subscription.dispose;
	}, []);
}
