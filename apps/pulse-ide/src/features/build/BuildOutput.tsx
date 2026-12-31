import { useEffect, useRef } from "react";

interface BuildOutputProps {
	runId?: string;
	logs: string[];
	error: string | null;
}

export default function BuildOutput({ runId, logs, error }: BuildOutputProps) {
	const output = useRef<HTMLPreElement>(null);
	const follow = useRef(true);
	const previousRun = useRef(runId);
	useEffect(() => {
		if (previousRun.current !== runId) {
			previousRun.current = runId;
			follow.current = true;
		}
		if (logs.length && follow.current && output.current)
			output.current.scrollTop = output.current.scrollHeight;
	}, [runId, logs]);
	return (
		<pre
			ref={output}
			onScroll={(event) => {
				const element = event.currentTarget;
				follow.current =
					element.scrollHeight - element.clientHeight - element.scrollTop < 24;
			}}
			className="min-h-0 min-w-0 flex-1 overflow-auto select-text whitespace-pre-wrap break-all p-ui-3 font-output text-xs text-ui-muted"
		>
			{[logs.length ? logs.join("\n") : "Output will appear here.", error]
				.filter(Boolean)
				.join("\n")}
		</pre>
	);
}
