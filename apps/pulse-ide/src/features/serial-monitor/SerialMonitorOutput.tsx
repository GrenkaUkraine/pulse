import { useEffect, useRef } from "react";
import { useSerialMonitorStore } from "./serial-monitor.store";

export default function SerialMonitorOutput() {
	const text = useSerialMonitorStore((state) => state.snapshot?.text ?? "");
	const output = useRef<HTMLPreElement>(null);
	const follow = useRef(true);
	useEffect(() => {
		if (!text) follow.current = true;
		if (follow.current && output.current)
			output.current.scrollTop = output.current.scrollHeight;
	}, [text]);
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
			{text || "Serial output will appear here."}
		</pre>
	);
}
