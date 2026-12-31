import { Channel } from "@tauri-apps/api/core";

export function subscribeChannel<T, R>(
	register: (channel: Channel<T>) => Promise<R>,
	unregister: (id: number) => Promise<void>,
	onMessage: (message: T) => void,
) {
	let disposed = false;
	let channel: Channel<T> | undefined;
	const ready = Promise.resolve().then(() => {
		if (disposed) return;
		channel = new Channel<T>((message) => {
			if (!disposed) onMessage(message);
		});
		return register(channel);
	});
	return {
		ready,
		dispose() {
			if (disposed) return;
			disposed = true;
			const id = channel?.id;
			if (id !== undefined) {
				const stop = () => unregister(id);
				void ready.then(stop, stop).catch(console.error);
			}
		},
	};
}
