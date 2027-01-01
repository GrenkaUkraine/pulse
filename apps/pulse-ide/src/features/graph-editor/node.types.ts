import type { DataPinType } from "../node-catalog/catalog.api";
import type { PinMode } from "../project/project.types";

export type PinControlKind =
	| "checkbox"
	| "integer"
	| "decimal"
	| "text"
	| "pin";
export type IntValue = { int: string };
export type PinValue = boolean | number | string | IntValue | { pin: string };

export interface PinRequirements {
	capabilities: string[];
	modes: PinMode[];
}

export interface NodeRequirements {
	backends: string[];
	features: { all: string[]; any: string[] };
}

interface PinBase {
	id: string;
	title?: string;
	direction: "input" | "output";
	maxConnections?: number | null;
	groupId?: string;
}

export type NodePinDefinition =
	| (PinBase & {
			dataType: "execution";
	  })
	| (PinBase & {
			dataType: DataPinType;
			defaultValue?: PinValue;
			control?: PinControlKind;
			showControl?: boolean;
			pinRequirements?: PinRequirements;
	  });

export type NodeKind = "event" | "action" | "flow" | "value" | "logic";

export interface InstancePin {
	id: string;
	title?: string;
}
export interface PinGroupDefinition {
	id: string;
	direction: "input";
	dataType: "int";
	initialCount: number;
	minCount: number;
	maxCount: number | null;
	initialIds: string[];
	titleTemplate: string;
	defaultValue: IntValue;
	showControl: boolean;
}

export interface NodeDefinition {
	id: string;
	title: string;
	description: string;
	icon: string;
	kind: NodeKind;
	category: { id: string; title: string };
	pins: NodePinDefinition[];
	pinGroups: PinGroupDefinition[];
	requirements?: NodeRequirements;
}

export function isNodeAvailable(
	kind: NodeKind,
	scope: "main" | "function" | "execution",
) {
	switch (scope) {
		case "function":
			return kind === "value" || kind === "logic";
		case "execution":
			return kind !== "event";
		case "main":
			return true;
	}
}

export interface NodeInstance {
	id: string;
	typeId: string;
	variableId: string | null;
	pinGroups: Record<string, InstancePin[]>;
	label: string | null;
	enabled: boolean;
	position: { x: number; y: number };
	values: Record<string, PinValue>;
}
