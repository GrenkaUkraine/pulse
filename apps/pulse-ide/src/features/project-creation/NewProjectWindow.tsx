import { getCurrentWindow } from "@tauri-apps/api/window";
import { message } from "@tauri-apps/plugin-dialog";
import { useEffect, useRef, useState } from "react";
import CreationWindow from "../../shared/ui/CreationWindow";
import { openProjectPreparationWindow } from "../project-preparation/preparation.api";
import ProjectDetailsFields from "./ProjectDetailsFields";
import ProjectTargetFields from "./ProjectTargetFields";
import {
	createProject,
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
	const [isCreating, setIsCreating] = useState(false);
	const creating = useRef(false);

	function closeWindow() {
		if (creating.current) return;
		void getCurrentWindow().close().catch(console.error);
	}

	async function submitProject() {
		if (
			creating.current ||
			isSelectingFolder ||
			!draft.name.trim() ||
			!draft.location.trim()
		)
			return;
		creating.current = true;
		setIsCreating(true);
		try {
			await createProject(draft);
			await openProjectPreparationWindow().catch(console.error);
			void getCurrentWindow().close().catch(console.error);
		} catch (error) {
			console.error("Failed to create project:", error);
			await message(String(error), {
				title: "Cannot create project",
				kind: "error",
			}).catch(console.error);
			return;
		} finally {
			creating.current = false;
			setIsCreating(false);
		}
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
			if (
				event.key === "Escape" &&
				!event.defaultPrevented &&
				!creating.current
			) {
				event.preventDefault();
				void getCurrentWindow().close().catch(console.error);
			}
		}
		window.addEventListener("keydown", onKeyDown);
		return () => window.removeEventListener("keydown", onKeyDown);
	}, []);

	return (
		<CreationWindow
			title="Project details"
			description="Set up your project and choose a target board."
			submitLabel="Create Project"
			busy={isCreating}
			submitDisabled={
				isSelectingFolder || !draft.name.trim() || !draft.location.trim()
			}
			onCancel={closeWindow}
			onSubmit={() => void submitProject()}
		>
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
		</CreationWindow>
	);
}
