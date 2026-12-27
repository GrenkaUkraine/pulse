import { ExclamationCircleIcon } from "@heroicons/react/16/solid";
import type { GraphDiagnostic } from "./diagnostics.types";

interface DiagnosticItemProps {
	diagnostic: GraphDiagnostic;
	nodeTitle: string;
	portTitle?: string;
	onSelect?: () => void;
}

export default function DiagnosticItem({
	diagnostic,
	nodeTitle,
	portTitle,
	onSelect,
}: DiagnosticItemProps) {
	return (
		<button
			type="button"
			disabled={!onSelect}
			onClick={onSelect}
			className="flex w-full items-start gap-ui-2 border-b border-ui-border px-ui-3 py-ui-2 text-left outline-none enabled:hover:bg-ui-gray-3 focus-visible:bg-ui-accent-3"
		>
			<ExclamationCircleIcon
				aria-hidden="true"
				className="mt-0.5 size-4 shrink-0 text-ui-error-foreground"
			/>
			<span className="flex min-w-0 flex-col gap-ui-1">
				<span className="break-words text-xs text-ui-foreground">
					{diagnostic.message}
				</span>
				<span className="break-words text-xs text-ui-muted">
					{nodeTitle}
					{portTitle ? ` · ${portTitle}` : ""}
				</span>
			</span>
		</button>
	);
}
