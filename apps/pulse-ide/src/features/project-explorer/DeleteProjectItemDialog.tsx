import { AlertDialog, Button, Text } from "@radix-ui/themes";
import { useEffect, useRef, useState } from "react";
import { getRoutineUsage, type RoutineUsage } from "../graph-editor/graph.api";
import { flushGraphChanges, useGraphStore } from "../graph-editor/graph.store";

export type DeleteProjectTarget = { id: string; name: string } & (
	| { kind: "folder" }
	| { kind: "routine"; title: "Function" | "Event" }
);

export default function DeleteProjectItemDialog({
	graphId,
	target,
	onClose,
}: {
	graphId: string;
	target: DeleteProjectTarget;
	onClose: () => void;
}) {
	const [usage, setUsage] = useState<RoutineUsage | null>(null);
	const [error, setError] = useState<string | null>(null);
	const [busy, setBusy] = useState(false);
	const submitting = useRef(false);
	const { id, kind } = target;
	const title = kind === "folder" ? "Folder" : target.title;

	useEffect(() => {
		if (kind === "folder") return;
		let active = true;
		void getRoutineUsage(graphId, id).then(
			(value) => {
				if (active) setUsage(value);
			},
			(reason) => {
				if (active) setError(String(reason));
			},
		);
		return () => {
			active = false;
		};
	}, [graphId, id, kind]);

	async function confirm() {
		if (submitting.current || (kind === "routine" && !usage)) return;
		submitting.current = true;
		setBusy(true);
		try {
			if (!(await flushGraphChanges())) {
				setError("Could not save pending graph edits. Try again.");
				return;
			}
			const graph = useGraphStore.getState();
			if (graph.graphId !== graphId) return;
			const saved =
				kind === "folder"
					? await graph.mutate({ type: "deleteProjectFolder", graphId, id })
					: usage &&
						(await graph.mutate({
							type: "deleteRoutine",
							graphId,
							id,
							expected: usage,
						}));
			if (saved) {
				onClose();
			} else if (kind === "routine") {
				setUsage(null);
				setError(
					"Could not delete. Review the current usage before trying again.",
				);
				try {
					setUsage(await getRoutineUsage(graphId, id));
				} catch (reason) {
					setError(String(reason));
				}
			} else {
				setError(
					"Could not delete the folder. Only empty folders can be deleted.",
				);
			}
		} finally {
			submitting.current = false;
			setBusy(false);
		}
	}

	return (
		<AlertDialog.Root
			open
			onOpenChange={(open) => {
				if (!open && !submitting.current) onClose();
			}}
		>
			<AlertDialog.Content size="2" maxWidth="460px">
				<AlertDialog.Title>Delete {title}?</AlertDialog.Title>
				<AlertDialog.Description size="2">
					{kind === "folder" ? (
						<>
							Delete the empty folder <strong>{target.name}</strong>? You can
							undo this change.
						</>
					) : (
						<>
							Delete <strong>{target.name}</strong>
							{title === "Function" ? " and its graph" : ""}? You can undo this
							change.
						</>
					)}
				</AlertDialog.Description>
				{usage && (
					<Text as="p" size="2" className="mt-ui-3">
						Also removes {usage.callNodes}{" "}
						{usage.callNodes === 1 ? "call node" : "call nodes"}
						{usage.handlerNodes > 0 ? ", the On node," : ""} and {usage.wires}{" "}
						{usage.wires === 1 ? "wire" : "wires"}.
					</Text>
				)}
				{kind === "routine" && !usage && !error && (
					<Text as="p" size="2" className="mt-ui-3">
						Checking usage…
					</Text>
				)}
				{error && (
					<Text as="p" role="alert" size="2" color="red" className="mt-ui-3">
						{error}
					</Text>
				)}
				<div className="mt-ui-4 flex justify-end gap-ui-2">
					<AlertDialog.Cancel>
						<Button type="button" variant="soft" color="gray" disabled={busy}>
							Cancel
						</Button>
					</AlertDialog.Cancel>
					<Button
						type="button"
						color="red"
						disabled={busy || (kind === "routine" && !usage)}
						onClick={() => void confirm()}
					>
						Delete
					</Button>
				</div>
			</AlertDialog.Content>
		</AlertDialog.Root>
	);
}
