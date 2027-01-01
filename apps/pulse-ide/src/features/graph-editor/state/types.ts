import type { EdgeChange, NodeChange } from "@xyflow/react";
import type { StoreApi } from "zustand";
import type { GraphDiagnostic } from "../../diagnostics/diagnostics.types";
import type { ProjectSettings } from "../../project/project.types";
import type { VariableDefinition } from "../../variables/variable.types";
import type {
	GraphAction,
	GraphComment,
	GraphSnapshot,
	PulseEdgeType,
	RoutineSignature,
	WirePoint,
} from "../graph.api";
import type { NodeDefinition, NodeInstance } from "../node.types";
import type { PulseNodeType } from "../PulseNode";

export interface ProjectItemSelection {
	kind: "folder" | "routine";
	id: string;
}

export interface GraphState {
	selectedProjectItem: ProjectItemSelection | null;
	selectProjectItem: (item: ProjectItemSelection | null) => void;
	variables: VariableDefinition[];
	nodeDefinitions: NodeDefinition[];
	selectedVariableId: string | null;
	selectVariable: (id: string | null) => void;
	graphId: string | null;
	activeRoutine: string | null;
	routines: RoutineSignature[];
	openRoutine: (id: string | null) => Promise<boolean>;
	snapshotRevision: number;
	projectPath: string | null;
	project: ProjectSettings | null;
	nodes: PulseNodeType[];
	edges: PulseEdgeType[];
	comments: GraphComment[];
	wirePointPreview: WirePoint | null;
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
	saveProject: (options?: { choosePath?: boolean }) => Promise<boolean>;
	mutate: (action: GraphAction) => Promise<boolean>;
	onNodesChange: (changes: NodeChange<PulseNodeType>[]) => void;
	onEdgesChange: (changes: EdgeChange[]) => void;
}

export type GraphAccess = Pick<StoreApi<GraphState>, "getState" | "setState">;
export type ApplySnapshot = (snapshot: GraphSnapshot) => void;
export interface GraphSession {
	queue: Promise<unknown>;
	moveSequence: number;
	latestSnapshot: GraphSnapshot | undefined;
	queuedRequests: number;
	failedRequests: number;
	pendingConnections: Map<number, PulseEdgeType>;
	confirmedIds: Map<string, string>;
	pendingPositions: Map<
		string,
		{ position: NodeInstance["position"]; sequence: number }
	>;
}
