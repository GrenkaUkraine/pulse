import {
	AdjustmentsHorizontalIcon,
	ArrowDownTrayIcon,
	ArrowPathIcon,
	ArrowsRightLeftIcon,
	ArrowsUpDownIcon,
	ArrowTrendingUpIcon,
	ArrowUpTrayIcon,
	BoltIcon,
	CalculatorIcon,
	CheckCircleIcon,
	ChevronDownIcon,
	ChevronLeftIcon,
	ChevronRightIcon,
	ChevronUpIcon,
	ClockIcon,
	CubeIcon,
	DivideIcon,
	EqualsIcon,
	HashtagIcon,
	MinusIcon,
	NoSymbolIcon,
	PercentBadgeIcon,
	PlusIcon,
	VariableIcon,
	XMarkIcon,
} from "@heroicons/react/24/outline";
import type { NodeKind } from "../../features/graph-editor/node.types";

const nodeIcons = new Map<string, typeof CubeIcon>([
	["variable", VariableIcon],
	["bolt", BoltIcon],
	["arrow-path", ArrowPathIcon],
	["arrows-right-left", ArrowsRightLeftIcon],
	["clock", ClockIcon],
	["arrow-up-tray", ArrowUpTrayIcon],
	["arrow-down-tray", ArrowDownTrayIcon],
	["check-circle", CheckCircleIcon],
	["hashtag", HashtagIcon],
	["no-symbol", NoSymbolIcon],
	["calculator", CalculatorIcon],
	["equals", EqualsIcon],
	["greater-than", ChevronRightIcon],
	["less-than", ChevronLeftIcon],
	["plus", PlusIcon],
	["minus", MinusIcon],
	["x-mark", XMarkIcon],
	["divide", DivideIcon],
	["percent-badge", PercentBadgeIcon],
	["chevron-down", ChevronDownIcon],
	["chevron-up", ChevronUpIcon],
	["adjustments-horizontal", AdjustmentsHorizontalIcon],
	["arrows-up-down", ArrowsUpDownIcon],
	["arrow-trending-up", ArrowTrendingUpIcon],
]);

export function getNodeIcon(key: string | undefined): typeof CubeIcon {
	return nodeIcons.get(key ?? "") ?? CubeIcon;
}

export const nodeIconColors = {
	event: "text-node-event-icon",
	action: "text-node-action-icon",
	flow: "text-node-flow-icon",
	value: "text-node-value-icon",
	logic: "text-node-logic-icon",
} satisfies Record<NodeKind, string>;
