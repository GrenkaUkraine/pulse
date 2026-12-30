import type { ChangeEvent, KeyboardEvent } from "react";
import { useRef, useState } from "react";
import { clearInputRejection, trackInputCommit } from "./project.inputs";

export function useEditableField<T extends string | number>({
	value,
	parse,
	onCommit,
}: {
	value: T;
	parse: (draft: string) => T | undefined;
	onCommit: (value: T) => Promise<boolean>;
}) {
	const [draft, setDraft] = useState<{ text: string } | null>(null);
	const edit = useRef<typeof draft>(null);
	const pending = useRef(0);

	function commit() {
		const submitted = edit.current;
		if (!submitted) return;
		edit.current = null;

		const parsed = parse(submitted.text);
		if (parsed === value && pending.current === 0) {
			setDraft(null);
			return;
		}
		pending.current++;
		const result =
			parsed === undefined ? Promise.resolve(false) : onCommit(parsed);
		void trackInputCommit(result).then(() => {
			pending.current--;
			setDraft((current) => (current === submitted ? null : current));
		});
	}

	return {
		value: draft?.text ?? String(value),
		onChange(event: ChangeEvent<HTMLInputElement>) {
			clearInputRejection();
			edit.current = { text: event.target.value };
			setDraft(edit.current);
		},
		onBlur: commit,
		onKeyDown(event: KeyboardEvent<HTMLInputElement>) {
			if (event.nativeEvent.isComposing) return;
			if (event.key === "Enter" || event.key === "Escape") {
				event.preventDefault();
				event.stopPropagation();
				if (event.key === "Escape") {
					edit.current = null;
					setDraft(null);
					clearInputRejection();
				}
				event.currentTarget.blur();
			}
		},
	};
}
