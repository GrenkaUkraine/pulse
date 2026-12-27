import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { useCallback, useEffect, useState } from "react";
import {
	cancelProjectPreparation,
	startProjectPreparation,
} from "./preparation.api";
import type { PreparationSnapshot } from "./preparation.types";

export function usePreparation() {
	const [snapshot, setSnapshot] = useState<PreparationSnapshot | null>(null);
	const [error, setError] = useState<string | null>(null);
	const [retrying, setRetrying] = useState(false);
	const accept = useCallback((next: PreparationSnapshot) => {
		setSnapshot((current) => {
			if (
				current &&
				(current.generation > next.generation ||
					(current.generation === next.generation &&
						current.sequence > next.sequence))
			)
				return current;
			return next;
		});
	}, []);

	useEffect(() => {
		let disposed = false;
		let unlisten: UnlistenFn | undefined;
		async function connect() {
			const stop = await listen<PreparationSnapshot>(
				"preparation-updated",
				(event) => {
					if (!disposed) accept(event.payload);
				},
			);
			if (disposed) {
				stop();
				return;
			}
			unlisten = stop;
			const initial = await startProjectPreparation();
			if (!disposed) accept(initial);
		}
		void connect().catch((reason) => {
			if (!disposed) setError(String(reason));
			console.error(reason);
		});
		return () => {
			disposed = true;
			unlisten?.();
		};
	}, [accept]);

	async function retry() {
		if (retrying) return;
		setRetrying(true);
		setError(null);
		try {
			accept(await startProjectPreparation(true));
		} catch (reason) {
			setError(String(reason));
			console.error(reason);
		} finally {
			setRetrying(false);
		}
	}

	async function cancel() {
		if (!snapshot) return;
		try {
			await cancelProjectPreparation(snapshot.runId);
		} catch (reason) {
			setError(String(reason));
			console.error(reason);
		}
	}

	return { snapshot, error, retrying, retry, cancel };
}
