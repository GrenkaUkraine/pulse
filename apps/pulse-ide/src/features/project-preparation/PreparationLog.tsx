import { ChevronRightIcon } from "@heroicons/react/16/solid";
import { useEffect, useId, useRef, useState } from "react";
import { cn } from "../../shared/lib/cn";

export default function PreparationLog({ logs }: { logs: string[] }) {
	const [open, setOpen] = useState(false);
	const id = useId();
	const output = useRef<HTMLPreElement>(null);
	useEffect(() => {
		if (open && logs.length && output.current)
			output.current.scrollTop = output.current.scrollHeight;
	}, [logs, open]);
	return (
		<section
			className={cn(
				"flex min-h-0 min-w-0 flex-col overflow-hidden rounded-ui-2 border border-ui-border",
				open ? "flex-1" : "shrink-0",
			)}
		>
			<button
				type="button"
				aria-expanded={open}
				aria-controls={id}
				onClick={() => setOpen((value) => !value)}
				className="flex shrink-0 cursor-pointer items-center gap-ui-1 px-ui-3 py-ui-2 text-left text-xs text-ui-muted"
			>
				<ChevronRightIcon
					aria-hidden="true"
					className={cn("size-3 shrink-0", open && "rotate-90")}
				/>
				Details
			</button>
			<pre
				id={id}
				ref={output}
				hidden={!open}
				className="min-h-0 min-w-0 flex-1 overflow-auto whitespace-pre-wrap break-all border-t border-ui-border bg-ui-background p-ui-3 font-output text-xs text-ui-muted"
			>
				{logs.length ? logs.join("\n") : "Waiting for output..."}
			</pre>
		</section>
	);
}
