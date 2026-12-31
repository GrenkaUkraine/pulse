import { TextField } from "@radix-ui/themes";
import { useEditableField } from "../../project/useEditableField";

interface NumberControlProps<T extends number | string> {
	value: T;
	label: string;
	integer: boolean;
	parse: (draft: string) => T | undefined;
	onChange: (value: T) => Promise<boolean>;
}

export default function NumberControl<T extends number | string>({
	value,
	label,
	integer,
	parse,
	onChange,
}: NumberControlProps<T>) {
	const field = useEditableField({
		value,
		parse,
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
