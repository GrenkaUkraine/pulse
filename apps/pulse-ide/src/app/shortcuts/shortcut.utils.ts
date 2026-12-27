import type { ShortcutBinding } from "./shortcut.types";

export function matchesShortcut(
	event: KeyboardEvent,
	binding: ShortcutBinding,
): boolean {
	return (
		event.code === binding.code &&
		(event.ctrlKey || event.metaKey) === Boolean(binding.primary) &&
		event.shiftKey === Boolean(binding.shift) &&
		event.altKey === Boolean(binding.alt) &&
		!(event.ctrlKey && event.metaKey)
	);
}

export function getShortcutLabel(
	bindings: ShortcutBinding[],
): string | undefined {
	const binding = bindings[0];
	if (!binding) return undefined;
	return [
		binding.primary && (/Mac/.test(navigator.platform) ? "Cmd" : "Ctrl"),
		binding.alt && "Alt",
		binding.shift && "Shift",
		binding.code.replace(/^(Key|Digit)/, ""),
	]
		.filter(Boolean)
		.join("+");
}
