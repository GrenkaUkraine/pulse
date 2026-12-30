const pending = new Set<Promise<boolean>>();
let rejected = false;

export function clearInputRejection() {
	rejected = false;
	document.removeEventListener("pointerdown", clearInputRejection, true);
}

export function trackInputCommit(result: Promise<boolean>) {
	const commit = result.catch(() => false);
	pending.add(commit);
	void commit.then((accepted) => {
		pending.delete(commit);
		if (!accepted) {
			rejected = true;
			// A button click can arrive after the blur handler has already finished.
			document.addEventListener("pointerdown", clearInputRejection, {
				capture: true,
				once: true,
			});
		}
	});
	return commit;
}

export function blurActiveInput() {
	const active = document.activeElement;
	if (
		active instanceof HTMLElement &&
		active.matches("input, textarea, [contenteditable='true']")
	) {
		active.blur();
		active.focus({ preventScroll: true });
	}
}

export async function commitActiveInput(): Promise<boolean> {
	blurActiveInput();
	const alreadyRejected = rejected;
	const accepted = await Promise.all(pending);
	clearInputRejection();
	return !alreadyRejected && accepted.every(Boolean);
}
