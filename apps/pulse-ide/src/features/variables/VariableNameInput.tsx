import { TextField } from "@radix-ui/themes";
import { useEffect, useState } from "react";

interface VariableNameInputProps {
	value: string;
	onCommit: (name: string) => Promise<boolean>;
}

export default function VariableNameInput({
	value,
	onCommit,
}: VariableNameInputProps) {
	const [draft, setDraft] = useState(value);
	useEffect(() => setDraft(value), [value]);
	async function commit() {
		const name = draft.trim();
		if (name === value) return;
		if (!/^[A-Za-z_][A-Za-z0-9_]*$/.test(name) || !(await onCommit(name)))
			setDraft(value);
	}
	return (
		<TextField.Root
			size="1"
			aria-label="Variable name"
			value={draft}
			onChange={(event) => setDraft(event.target.value)}
			onBlur={() => void commit()}
			onKeyDown={(event) => {
				if (event.key === "Enter") event.currentTarget.blur();
				if (event.key === "Escape") {
					setDraft(value);
					event.stopPropagation();
				}
			}}
		/>
	);
}
