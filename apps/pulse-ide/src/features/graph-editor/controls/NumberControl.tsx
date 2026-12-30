import { TextField } from "@radix-ui/themes";
import { useEditableField } from "../../project/useEditableField";

interface NumberControlProps {
	value: number;
	label: string;
	integer: boolean;
	onChange: (value: number) => Promise<boolean>;
}

export default function NumberControl({
	value,
	label,
	integer,
	onChange,
}: NumberControlProps) {
	const field = useEditableField({
		value,
		parse(draft) {
			const parsed = Number(draft);
			if (
				draft.trim() &&
				Number.isFinite(parsed) &&
				(!integer || Number.isSafeInteger(parsed))
			)
				return parsed;
		},
		onCommit: onChange,
	});
	return (
		<TextField.Root
			size="1"
			aria-label={label}
			className="w-20"
			inputMode={integer ? "numeric" : "decimal"}
			{...field}
		/>
	);
}
