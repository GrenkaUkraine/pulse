import { Checkbox, Text, TextField } from "@radix-ui/themes";
import { invoke } from "@tauri-apps/api/core";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useCallback, useEffect, useRef, useState } from "react";

import CreationWindow from "../../shared/ui/CreationWindow";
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
	const [modeEnabled, setModeEnabled] = useState(false);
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
				modeEnabled,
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
		<CreationWindow
			title={`${kind} details`}
			submitLabel={`Create ${kind}`}
			cancelLabel={created ? "Close" : "Cancel"}
			busy={busy}
			submitDisabled={created || !graphId || !section || !name.trim()}
			onCancel={closeWindow}
			onSubmit={() => void submit()}
		>
			<label htmlFor="item-name" className="flex flex-col gap-ui-2">
				<Text size="2" weight="medium">
					Name
				</Text>
				<TextField.Root
					id="item-name"
					ref={nameInput}
					value={name}
					disabled={created}
					onChange={(event) => {
						setName(event.target.value);
						setError(null);
					}}
				/>
			</label>
			{kind !== "Folder" && (
				<label htmlFor="item-mode" className="flex items-center gap-ui-2">
					<Checkbox
						id="item-mode"
						checked={modeEnabled}
						disabled={created}
						onCheckedChange={(checked) => setModeEnabled(checked === true)}
					/>
					<Text size="2">
						{kind === "Function" ? "Execution ports" : "Processing graph"}
					</Text>
				</label>
			)}
			{(error || !graphId || !section) && (
				<Text role="alert" color="red" size="2">
					{error ?? "The active project is unavailable."}
				</Text>
			)}
		</CreationWindow>
	);
}
