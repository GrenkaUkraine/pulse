import { Button, Text, TextField } from "@radix-ui/themes";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useCallback, useEffect, useRef, useState } from "react";

import type { ProjectFolderSection } from "../project/project.types";

export default function NewProjectItemWindow({
	kind,
	graphId,
	section,
	folderId,
}: {
	kind: "Function" | "Event" | "Folder";
	graphId: string | null;
	section: ProjectFolderSection | null;
	folderId: string | null;
}) {
	const [name, setName] = useState("");
	const [error, setError] = useState<string | null>(null);
	const [busy, setBusy] = useState(false);
	const [created, setCreated] = useState(false);
	const nameInput = useRef<HTMLInputElement>(null);
	const submitting = useRef(false);

	const closeWindow = useCallback(() => {
		if (!submitting.current)
			void getCurrentWindow().close().catch(console.error);
	}, []);

	async function submit() {
		if (submitting.current || created || !graphId || !section || !name.trim())
			return;
		submitting.current = true;
		setBusy(true);
		setError(null);
		try {
			await invoke("create_project_item", {
				graphId,
				section,
				folderId,
				name: name.trim(),
			});
			setCreated(true);
			await getCurrentWindow().close();
		} catch (reason) {
			setError(String(reason));
		} finally {
			submitting.current = false;
			setBusy(false);
		}
	}

	useEffect(() => {
		nameInput.current?.focus();
		function onKeyDown(event: KeyboardEvent) {
			if (
				event.key === "Escape" &&
				!event.defaultPrevented &&
				!submitting.current
			) {
				event.preventDefault();
				closeWindow();
			}
		}
		window.addEventListener("keydown", onKeyDown);
		return () => window.removeEventListener("keydown", onKeyDown);
	}, [closeWindow]);

	return (
		<main className="flex h-screen flex-col overflow-hidden bg-ui-panel text-ui-foreground">
			<form
				className="flex min-h-0 flex-1 flex-col"
				onSubmit={(event) => {
					event.preventDefault();
					void submit();
				}}
			>
				<div className="flex min-h-0 flex-1 flex-col gap-ui-2 overflow-auto p-ui-4">
					<label htmlFor="item-name" className="flex flex-col gap-ui-2">
						<Text size="2" weight="medium">
							Name
						</Text>
						<TextField.Root
							id="item-name"
							ref={nameInput}
							value={name}
							disabled={busy || created}
							onChange={(event) => {
								setName(event.target.value);
								setError(null);
							}}
						/>
					</label>
					{(error || !graphId || !section) && (
						<Text role="alert" color="red" size="2">
							{error ?? "The active project is unavailable."}
						</Text>
					)}
				</div>
				<div className="flex shrink-0 justify-end gap-ui-3 border-t border-ui-border p-ui-4">
					<Button
						type="button"
						variant="soft"
						color="gray"
						onClick={closeWindow}
						disabled={busy}
					>
						{created ? "Close" : "Cancel"}
					</Button>
					<Button
						type="submit"
						disabled={busy || created || !graphId || !section || !name.trim()}
					>
						Create {kind}
					</Button>
				</div>
			</form>
		</main>
	);
}
