import { create } from "zustand";
import type { NodeDefinition } from "../graph-editor/node.types";
import type { VariableOperation } from "../variables/variable.types";
import {
	getNodeCatalog,
	type PinType,
	type StandardTypes,
} from "./catalog.api";

export const recentNodeLimit = 3;
const recentHistoryLimit = 12;

export function variableNodeKey(
	variableId: string,
	operation: VariableOperation,
) {
	return `variable:${variableId}:${operation}`;
}

interface CatalogState {
	definitions: NodeDefinition[];
	dataTypes: StandardTypes | null;
	recentNodeIds: string[];
	rememberNode: (key: string) => void;
	status: "idle" | "loading" | "ready" | "error";
	error: string | null;
	loadCatalog: (reload?: boolean) => Promise<void>;
}

let loading: Promise<void> | undefined;

export const useCatalogStore = create<CatalogState>((set, get) => ({
	definitions: [],
	dataTypes: null,
	recentNodeIds: [],
	rememberNode(key) {
		set(({ recentNodeIds }) => ({
			recentNodeIds: [key, ...recentNodeIds.filter((id) => id !== key)].slice(
				0,
				recentHistoryLimit,
			),
		}));
	},
	status: "idle",
	error: null,
	loadCatalog(reload = false) {
		if (!reload && get().status === "ready") return Promise.resolve();
		if (loading) return loading;
		set({ status: "loading", error: null });
		loading = getNodeCatalog()
			.then(({ definitions, dataTypes }) => {
				set({ definitions, dataTypes, status: "ready" });
			})
			.catch((reason: unknown) => {
				console.error("Failed to load catalog:", reason);
				set({ error: String(reason), status: "error" });
			})
			.finally(() => {
				loading = undefined;
			});
		return loading;
	},
}));

export function getPinColor(
	types: StandardTypes | null,
	type: PinType | undefined,
): string {
	return type && type !== "execution"
		? (types?.[type]?.color ?? "white")
		: "white";
}

export function usePinColor(type: PinType | undefined): string {
	return useCatalogStore((state) => getPinColor(state.dataTypes, type));
}
