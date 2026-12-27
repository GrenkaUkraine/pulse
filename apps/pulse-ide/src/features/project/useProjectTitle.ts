import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect } from "react";
import { useGraphStore } from "../graph-editor/graph.store";

export function useProjectTitle() {
	const name = useGraphStore((state) => state.project?.name);
	const dirty = useGraphStore(
		(state) =>
			state.dirty ||
			state.pending > 0 ||
			state.nodes.some((node) => node.dragging),
	);
	useEffect(() => {
		const title = name
			? `${name}${dirty ? " *" : ""} — Pulse IDE`
			: "Pulse IDE";
		document.title = title;
		void getCurrentWindow().setTitle(title).catch(console.error);
	}, [name, dirty]);
}
