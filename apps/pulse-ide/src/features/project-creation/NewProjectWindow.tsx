import { Button, Heading, Text } from "@radix-ui/themes";
import { getCurrentWindow } from "@tauri-apps/api/window";
import { useEffect, useRef, useState } from "react";
import ProjectDetailsFields from "./ProjectDetailsFields";
import ProjectTargetFields from "./ProjectTargetFields";
import {
	getDefaultProjectLocation,
	selectProjectFolder,
} from "./project-creation.api";
import type { ProjectDraft } from "./project-creation.types";

export default function NewProjectWindow() {
	const [draft, setDraft] = useState<ProjectDraft>({
		name: "",
		location: "",
		boardId: "arduino.uno",
	});
	const [isSelectingFolder, setIsSelectingFolder] = useState(false);
	const nameInput = useRef<HTMLInputElement>(null);

	function closeWindow() {
		void getCurrentWindow().close().catch(console.error);
	}

	function updateDraft(values: Partial<ProjectDraft>) {
		setDraft((current) => ({ ...current, ...values }));
	}

	async function browseFolder() {
		if (isSelectingFolder) return;
		setIsSelectingFolder(true);
		try {
			const location = await selectProjectFolder(
				draft.location || (await getDefaultProjectLocation()),
			);
			if (location !== null) updateDraft({ location });
		} catch (error) {
			console.error(error);
		} finally {
			setIsSelectingFolder(false);
		}
	}

	useEffect(() => {
		let active = true;
		void getDefaultProjectLocation()
			.then((location) => {
				if (active) {
					setDraft((current) => ({
						...current,
						location: current.location || location,
					}));
				}
			})
			.catch(console.error);
		return () => {
			active = false;
		};
	}, []);

	useEffect(() => {
		nameInput.current?.focus();
		function onKeyDown(event: KeyboardEvent) {
			if (event.key === "Escape" && !event.defaultPrevented) {
				event.preventDefault();
				void getCurrentWindow().close().catch(console.error);
			}
		}
		window.addEventListener("keydown", onKeyDown);
		return () => window.removeEventListener("keydown", onKeyDown);
	}, []);

	return (
		<main className="flex h-screen flex-col overflow-hidden bg-ui-panel text-ui-foreground">
			<form
				className="flex min-h-0 flex-1 flex-col"
				onSubmit={(event) => event.preventDefault()}
			>
				<div className="flex min-h-0 flex-1 flex-col gap-ui-4 overflow-y-auto p-ui-4">
					<div className="flex flex-col gap-ui-2">
						<Heading size="4">Project details</Heading>
						<Text size="2" color="gray">
							Set up your project and choose a target board.
						</Text>
					</div>
					<ProjectDetailsFields
						draft={draft}
						onChange={updateDraft}
						nameRef={nameInput}
						onBrowse={() => void browseFolder()}
						isSelectingFolder={isSelectingFolder}
					/>
					<ProjectTargetFields
						boardId={draft.boardId}
						onBoardChange={(boardId) => updateDraft({ boardId })}
					/>
				</div>
				<div className="flex shrink-0 justify-end gap-ui-3 border-t border-ui-border px-ui-4 py-ui-4">
					<Button
						type="button"
						variant="soft"
						color="gray"
						onClick={closeWindow}
					>
						Cancel
					</Button>
					<Button
						type="submit"
						title="Project creation will be available later"
						disabled
					>
						Create Project
					</Button>
				</div>
			</form>
		</main>
	);
}
