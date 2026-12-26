import "@radix-ui/themes/styles.css";
import { Theme } from "@radix-ui/themes";
import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import NewProjectWindow from "./features/project-creation/NewProjectWindow";
import "./App.css";

const newProjectWindow =
	new URLSearchParams(window.location.search).get("window") === "new-project";

ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
	<React.StrictMode>
		<Theme accentColor="crimson" radius="large" appearance="dark">
			{newProjectWindow ? <NewProjectWindow /> : <App />}
		</Theme>
	</React.StrictMode>,
);
