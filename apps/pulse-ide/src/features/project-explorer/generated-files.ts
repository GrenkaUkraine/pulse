import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";
import { useGraphStore } from "../graph-editor/graph.store";

type GeneratedFiles = Record<string, string>;

export type GeneratedPreview =
	| { status: "idle" | "loading" }
	| { status: "ready"; files: GeneratedFiles }
	| { status: "error"; message: string };

type PreviewResult = Extract<GeneratedPreview, { status: "ready" | "error" }>;

export function useGeneratedFiles(enabled: boolean): GeneratedPreview {
	const graphId = useGraphStore((state) => state.graphId);
	const revision = useGraphStore((state) => state.snapshotRevision);
	const unavailable = useGraphStore((state) => state.status === "error");
	const ready = useGraphStore(
		(state) =>
			state.status === "ready" && !state.pending && !state.transitioning,
	);
	const key = enabled && ready && graphId ? `${graphId}:${revision}` : null;
	const [result, setResult] = useState<{
		key: string;
		preview: PreviewResult;
	} | null>(null);

	useEffect(() => {
		if (!key || !graphId) return;
		let cancelled = false;
		const timer = window.setTimeout(() => {
			void invoke<GeneratedFiles>("preview_project_files", { graphId })
				.then((files) => {
					if (!cancelled)
						setResult({ key, preview: { status: "ready", files } });
				})
				.catch((reason) => {
					if (!cancelled)
						setResult({
							key,
							preview: { status: "error", message: String(reason) },
						});
				});
		}, 120);
		return () => {
			cancelled = true;
			window.clearTimeout(timer);
		};
	}, [graphId, key]);

	if (!enabled) return { status: "idle" };
	if (unavailable)
		return { status: "error", message: "The project is unavailable." };
	return result?.key === key ? result.preview : { status: "loading" };
}

export type GeneratedEntry =
	| { kind: "file"; name: string; path: string }
	| { kind: "folder"; name: string; path: string; entries: GeneratedEntry[] };

export function groupGeneratedFiles(
	paths: string[],
	prefix = "",
): GeneratedEntry[] {
	const folders = new Map<string, string[]>();
	const files: GeneratedEntry[] = [];
	for (const path of paths) {
		const slash = path.indexOf("/");
		if (slash < 0) {
			files.push({ kind: "file", name: path, path: prefix + path });
			continue;
		}
		const name = path.slice(0, slash);
		const siblings = folders.get(name) ?? [];
		siblings.push(path.slice(slash + 1));
		folders.set(name, siblings);
	}
	return [
		...Array.from(folders.keys())
			.sort()
			.map((name) => ({
				kind: "folder" as const,
				name,
				path: prefix + name,
				entries: groupGeneratedFiles(
					folders.get(name) ?? [],
					`${prefix}${name}/`,
				),
			})),
		...files.sort((a, b) => a.name.localeCompare(b.name)),
	];
}
