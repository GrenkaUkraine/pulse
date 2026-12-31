import "@fontsource-variable/jetbrains-mono";
import "@radix-ui/themes/styles.css";
import { Theme } from "@radix-ui/themes";
import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import NewProjectWindow from "./features/project-creation/NewProjectWindow";
import NewProjectItemWindow from "./features/project-explorer/NewProjectItemWindow";
import PreparationWindow from "./features/project-preparation/PreparationWindow";
import "./App.css";

const windowParams = new URLSearchParams(window.location.search);
const windowKind = windowParams.get("window");
const section = windowParams.get("section");
const content =
	windowKind === "new-project" ? (
		<NewProjectWindow />
	) : windowKind === "project-preparation" ? (
		<PreparationWindow />
	) : windowKind === "new-function" ||
		windowKind === "new-event" ||
		windowKind === "new-folder" ? (
		<NewProjectItemWindow
			kind={
				windowKind === "new-function"
					? "Function"
					: windowKind === "new-event"
						? "Event"
						: "Folder"
			}
			section={section === "functions" || section === "events" ? section : null}
			graphId={windowParams.get("graphId")}
			folderId={windowParams.get("folderId")}
		/>
	) : (
		<App />
	);

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
	<React.StrictMode>
		<Theme accentColor="crimson" radius="large" appearance="dark">
			{content}
		</Theme>
	</React.StrictMode>,
);
