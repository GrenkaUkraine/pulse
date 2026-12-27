import { useEffect } from "react";
import { useDeviceStore } from "./device.store";

export function useSerialPorts() {
	useEffect(() => {
		function refresh() {
			void useDeviceStore.getState().refresh();
		}
		refresh();
		const interval = window.setInterval(() => {
			if (document.visibilityState !== "hidden") refresh();
		}, 5000);
		window.addEventListener("focus", refresh);
		return () => {
			window.clearInterval(interval);
			window.removeEventListener("focus", refresh);
		};
	}, []);
}
