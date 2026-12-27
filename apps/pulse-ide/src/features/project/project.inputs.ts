export function commitActiveInput() {
	const active = document.activeElement;
	if (
		active instanceof HTMLElement &&
		active.matches("input, textarea, [contenteditable='true']")
	) {
		active.blur();
		active.focus({ preventScroll: true });
	}
}
