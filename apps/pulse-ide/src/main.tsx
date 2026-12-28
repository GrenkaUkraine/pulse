import "@fontsource-variable/jetbrains-mono";
import "@radix-ui/themes/styles.css";
import { Theme } from "@radix-ui/themes";
import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import NewProjectWindow from "./features/project-creation/NewProjectWindow";
import PreparationWindow from "./features/project-preparation/PreparationWindow";
import "./App.css";

const windowKind = new URLSearchParams(window.location.search).get("window");
const content =
	windowKind === "new-project" ? (
		<NewProjectWindow />
	) : windowKind === "project-preparation" ? (
		<PreparationWindow />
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
