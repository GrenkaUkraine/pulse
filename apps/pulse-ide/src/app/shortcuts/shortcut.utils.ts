import type { ShortcutBinding } from "./shortcut.types";

function matchesKey(event: KeyboardEvent, code: string): boolean {
	if (event.code === code) return true;
	if (event.code && event.code !== "Unidentified") return false;
	if (/^Key[A-Z]$/.test(code)) return event.key.toUpperCase() === code.slice(3);
	if (/^Digit[0-9]$/.test(code)) return event.key === code.slice(5);
	return event.key === code;
}

export function matchesShortcut(
	event: KeyboardEvent,
	binding: ShortcutBinding,
): boolean {
	return (
		matchesKey(event, binding.code) &&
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
