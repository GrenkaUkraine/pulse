import { TextField } from "@radix-ui/themes";
import { useEditableField } from "../project/useEditableField";

interface VariableNameInputProps {
	value: string;
	onCommit: (name: string) => Promise<boolean>;
}

export default function VariableNameInput({
	value,
	onCommit,
}: VariableNameInputProps) {
	const field = useEditableField({
		value,
		parse: (draft) => {
			const name = draft.trim();
			if (/^[A-Za-z_][A-Za-z0-9_]*$/.test(name)) return name;
		},
		onCommit,
	});
	return <TextField.Root size="1" aria-label="Variable name" {...field} />;
}
