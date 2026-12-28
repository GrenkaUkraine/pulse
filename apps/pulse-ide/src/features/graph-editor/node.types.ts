import type { PinMode } from "../project/project.types";

export type DataPinType = "boolean" | "int" | "float" | "string" | "pin";
export type PinType = "execution" | DataPinType;
export type PinControlKind =
	| "checkbox"
	| "integer"
	| "decimal"
	| "text"
	| "pin";
export type PinValue = boolean | number | string | { pin: string };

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

export interface NodeDefinition {
	id: string;
	title: string;
	description: string;
	icon: string;
	kind: NodeKind;
	category: { id: string; title: string };
	pins: NodePinDefinition[];
	requirements?: NodeRequirements;
}

export interface NodeInstance {
	id: string;
	typeId: string;
	variableId: string | null;
	label: string | null;
	enabled: boolean;
	position: { x: number; y: number };
	values: Record<string, PinValue>;
}
