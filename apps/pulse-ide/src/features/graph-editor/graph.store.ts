import {
	applyEdgeChanges,
	applyNodeChanges,
	type Edge,
	type EdgeChange,
	type NodeChange,
} from "@xyflow/react";
import { create } from "zustand";
import type { GraphDiagnostic } from "../diagnostics/diagnostics.types";
import { useCatalogStore } from "../node-catalog/catalog.store";
import {
	closeProject,
	openProject,
	saveProject,
	selectSaveProjectFile,
} from "../project/project.api";
import type { ProjectSettings } from "../project/project.types";
import { pinModeLabels } from "../project/project.types";
import type { VariableDefinition } from "../variables/variable.types";
import { previewConnection } from "./connection-preview";
import {
	applyGraphAction,
	type GraphAction,
	type GraphSnapshot,
	getGraph,
} from "./graph.api";
import type { NodeDefinition, NodeInstance } from "./node.types";
import type { PulseNodeType } from "./PulseNode";
import { resolveNodePins } from "./pin-groups";

interface GraphState {
	variables: VariableDefinition[];
	nodeDefinitions: NodeDefinition[];
	selectedVariableId: string | null;
	selectVariable: (id: string | null) => void;
	graphId: string | null;
	projectPath: string | null;
	project: ProjectSettings | null;
	nodes: PulseNodeType[];
	edges: Edge[];
	canUndo: boolean;
	canRedo: boolean;
	pending: number;
	status: "idle" | "loading" | "ready" | "error";
	loadGraph: (reload?: boolean) => Promise<void>;
	openProject: (path: string) => Promise<boolean>;
	openingProject: boolean;
	transitioning: boolean;
	dirty: boolean;
	diagnostics: GraphDiagnostic[];
	saving: boolean;
	closeProject: () => Promise<boolean>;
	saveProject: () => Promise<boolean>;
	mutate: (action: GraphAction) => Promise<boolean>;
	onNodesChange: (changes: NodeChange<PulseNodeType>[]) => void;
	onEdgesChange: (changes: EdgeChange[]) => void;
}

let queue: Promise<unknown> = Promise.resolve();
let moveSequence = 0;
let latestSnapshot: GraphSnapshot | undefined;
let queuedRequests = 0;
const pendingConnections = new Map<number, Edge>();
const confirmedIds = new Map<string, string>();
const pendingPositions = new Map<
	string,
	{ position: NodeInstance["position"]; sequence: number }
>();

export async function waitForGraphActions(): Promise<void> {
	let current: Promise<unknown>;
	do {
		current = queue;
		await current;
	} while (current !== queue);
}

export async function flushGraphChanges(): Promise<boolean> {
	const state = useGraphStore.getState();
	const moving = state.nodes
		.filter((node) => node.dragging)
		.map(({ id, position }) => ({ id, position }));
	const commit = moving.length
		? state.mutate({ type: "moveNodes", nodes: moving })
		: Promise.resolve(true);
	if (moving.length)
		useGraphStore.setState({
			nodes: state.nodes.map((node) =>
				node.dragging ? { ...node, dragging: false } : node,
			),
		});
	const committed = await commit;
	await waitForGraphActions();
	return committed;
}

function applySnapshot(snapshot: GraphSnapshot) {
	const definitions = [
		...useCatalogStore.getState().definitions,
		...snapshot.variableNodeDefinitions,
	];
	const previous = useGraphStore.getState();
	const errorNodeIds = new Set(
		snapshot.diagnostics.flatMap((diagnostic) => diagnostic.nodeIds),
	);
	const existingNodes = new Map(previous.nodes.map((node) => [node.id, node]));
	const existingEdges = new Map(previous.edges.map((edge) => [edge.id, edge]));
	const nodes: PulseNodeType[] = snapshot.nodes.map((instance) => {
		const definition = definitions.find((item) => item.id === instance.typeId);
		if (!definition) throw new Error(`Unknown node type: ${instance.typeId}`);
		const old = existingNodes.get(instance.id);
		const variable = snapshot.variables.find(
			(item) => item.id === instance.variableId,
		);
		return {
			...old,
			id: instance.id,
			type: "pulse",
			position:
				pendingPositions.get(instance.id)?.position ??
				(old?.dragging ? old.position : instance.position),
			data: {
				typeId: instance.typeId,
				variableId: instance.variableId,
				hasError: errorNodeIds.has(instance.id),
				title:
					instance.label ??
					(variable
						? `${instance.typeId.includes(".get.") ? "Get" : "Set"} ${variable.name}`
						: definition.title),
				enabled: instance.enabled,
				icon: definition.icon,
				kind: definition.kind,
				pins: resolveNodePins(definition, instance.pinGroups),
				pinGroups: definition.pinGroups,
				pinOptions: snapshot.project.pins
					.filter((pin) => pin.mode !== "unused")
					.map((pin) => ({
						value: pin.id,
						mode: pin.mode,
						capabilities: pin.capabilities,
						label: [pin.label, pin.name, pinModeLabels[pin.mode]]
							.filter(Boolean)
							.join(" · "),
					})),
				values: instance.values,
			},
		};
	});
	let edges: Edge[] = snapshot.edges.map((edge) => ({
		...existingEdges.get(edge.id),
		...edge,
		type: "pulse",
	}));
	for (const edge of pendingConnections.values()) {
		edges = previewConnection(edges, edge, nodes);
	}
	latestSnapshot = snapshot;
	useGraphStore.setState({
		variables: snapshot.variables,
		nodeDefinitions: definitions,
		selectedVariableId:
			previous.graphId === snapshot.id &&
			snapshot.variables.some(
				(variable) => variable.id === previous.selectedVariableId,
			)
				? previous.selectedVariableId
				: null,
		graphId: snapshot.id,
		projectPath: snapshot.projectPath,
		project: snapshot.project,
		nodes,
		edges,
		canUndo: snapshot.canUndo,
		canRedo: snapshot.canRedo,
		dirty: snapshot.dirty,
		diagnostics: snapshot.diagnostics,
		status: "ready",
	});
}

export const useGraphStore = create<GraphState>((set, get) => ({
	variables: [],
	nodeDefinitions: [],
	selectedVariableId: null,
	selectVariable: (selectedVariableId) =>
		set((state) => ({
			selectedVariableId,
			...(selectedVariableId
				? {
						nodes: state.nodes.map((node) => ({ ...node, selected: false })),
						edges: state.edges.map((edge) => ({ ...edge, selected: false })),
					}
				: {}),
		})),
	graphId: null,
	projectPath: null,
	openingProject: false,
	transitioning: false,
	dirty: false,
	diagnostics: [],
	saving: false,
	project: null,
	nodes: [],
	edges: [],
	canUndo: false,
	canRedo: false,
	pending: 0,
	status: "idle",
	async loadGraph(reload = false) {
		if (!reload && (get().status === "loading" || get().status === "ready"))
			return;
		set({ status: "loading" });
		const job = queue.then(async () => {
			try {
				await useCatalogStore.getState().loadCatalog(reload);
				if (useCatalogStore.getState().status !== "ready") {
					throw new Error(
						useCatalogStore.getState().error ?? "Catalog is unavailable",
					);
				}
				const snapshot = await getGraph();
				if (reload) {
					pendingConnections.clear();
					pendingPositions.clear();
					confirmedIds.clear();
				}
				applySnapshot(snapshot);
			} catch (reason) {
				console.error("Failed to load graph:", reason);
				set({ status: "error" });
			}
		});
		queue = job;
		await job;
	},
	openProject(path) {
		if (get().openingProject) return Promise.resolve(false);
		set({ openingProject: true, status: "loading" });
		const job = queue.then(async () => {
			let opened = false;
			try {
				set({ status: "loading" });
				const snapshot = await openProject(path);
				opened = true;
				await useCatalogStore.getState().loadCatalog(true);
				if (useCatalogStore.getState().status !== "ready") {
					throw new Error(
						useCatalogStore.getState().error ?? "Catalog is unavailable",
					);
				}
				pendingConnections.clear();
				pendingPositions.clear();
				confirmedIds.clear();
				set({ nodes: [], edges: [] });
				applySnapshot(snapshot);
				return true;
			} catch (reason) {
				console.error("Failed to open project:", reason);
				set({ status: opened || !latestSnapshot ? "error" : "ready" });
				return false;
			} finally {
				set({ openingProject: false });
			}
		});
		queue = job;
		return job;
	},
	async closeProject() {
		try {
			const snapshot = await closeProject();
			pendingConnections.clear();
			pendingPositions.clear();
			confirmedIds.clear();
			set({ nodes: [], edges: [] });
			applySnapshot(snapshot);
			return true;
		} catch (error) {
			console.error("Failed to close project:", error);
			return false;
		}
	},
	async saveProject() {
		const { graphId, projectPath, project, status } = get();
		if (
			get().openingProject ||
			get().saving ||
			status !== "ready" ||
			!graphId ||
			!project
		)
			return false;
		set({ saving: true });
		try {
			if (!(await flushGraphChanges())) return false;
			const path = projectPath
				? undefined
				: await selectSaveProjectFile(project.name);
			if (path === null) return false;
			const job = queue.then(async () => {
				const snapshot = await saveProject(graphId, path);
				applySnapshot(snapshot);
				return true;
			});
			queue = job.catch(() => undefined);
			return await job;
		} catch (error) {
			console.error("Failed to save project:", error);
			return false;
		} finally {
			set({ saving: false });
		}
	},
	mutate(action) {
		if (get().openingProject || get().transitioning || get().status !== "ready")
			return Promise.resolve(false);
		if (
			(action.type === "undo" || action.type === "redo") &&
			(get().pending > 0 || get().nodes.some((node) => node.dragging))
		)
			return Promise.resolve(false);
		set({ pending: get().pending + 1 });
		const sequence = ++moveSequence;
		queuedRequests += 1;
		if (action.type === "connect") {
			const edge: Edge = {
				id: crypto.randomUUID(),
				type: "pulse",
				source: action.source,
				sourceHandle: action.sourceHandle,
				target: action.target,
				targetHandle: action.targetHandle,
			};
			pendingConnections.set(sequence, edge);
			set({ edges: previewConnection(get().edges, edge, get().nodes) });
		}
		if (action.type === "moveNodes") {
			for (const node of action.nodes) {
				pendingPositions.set(node.id, { position: node.position, sequence });
			}
		}
		function clearPendingMoves() {
			if (action.type !== "moveNodes") return;
			for (const node of action.nodes) {
				if (pendingPositions.get(node.id)?.sequence === sequence)
					pendingPositions.delete(node.id);
			}
		}
		const job = queue.then(async () => {
			try {
				let request = action;
				if (action.type === "deleteElements") {
					request = {
						...action,
						edgeIds: action.edgeIds.map((id) => confirmedIds.get(id) ?? id),
					};
				} else if (action.type === "disconnect") {
					request = {
						...action,
						edgeId: confirmedIds.get(action.edgeId) ?? action.edgeId,
					};
				}
				const snapshot = await applyGraphAction(request);
				const pending = pendingConnections.get(sequence);
				if (pending) {
					const confirmed = snapshot.edges.find(
						(edge) =>
							edge.source === pending.source &&
							edge.sourceHandle === pending.sourceHandle &&
							edge.target === pending.target &&
							edge.targetHandle === pending.targetHandle,
					);
					if (confirmed) confirmedIds.set(pending.id, confirmed.id);
				}
				pendingConnections.delete(sequence);
				clearPendingMoves();
				applySnapshot(snapshot);

				return true;
			} catch (reason) {
				pendingConnections.delete(sequence);
				clearPendingMoves();
				try {
					applySnapshot(await getGraph());
				} catch (recoveryError) {
					if (latestSnapshot) applySnapshot(latestSnapshot);
					console.error("Failed to refresh graph:", recoveryError);
					set({ status: "error" });
				}
				console.error("Graph action failed:", action, reason);
				return false;
			} finally {
				queuedRequests -= 1;
				set({ pending: get().pending - 1 });
				if (queuedRequests === 0) confirmedIds.clear();
			}
		});
		queue = job;
		return job;
	},
	onNodesChange(changes) {
		if (get().openingProject || get().transitioning) return;
		const localChanges = changes.filter(
			(change) =>
				change.type === "position" ||
				change.type === "dimensions" ||
				change.type === "select",
		);
		set({
			nodes: applyNodeChanges(localChanges, get().nodes),
			...(changes.some((change) => change.type === "select" && change.selected)
				? { selectedVariableId: null }
				: {}),
		});
		const ids = new Set(
			changes.flatMap((change) =>
				change.type === "position" && change.dragging !== true
					? [change.id]
					: [],
			),
		);
		const nodes = get()
			.nodes.filter((node) => ids.has(node.id))
			.map(({ id, position }) => ({ id, position }));
		if (nodes.length > 0) void get().mutate({ type: "moveNodes", nodes });
	},
	onEdgesChange(changes) {
		set({
			edges: applyEdgeChanges(
				changes.filter((change) => change.type === "select"),
				get().edges,
			),
		});
	},
}));
