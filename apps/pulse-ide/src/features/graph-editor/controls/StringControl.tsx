import { TextField } from "@radix-ui/themes";
import { useEditableField } from "../../project/useEditableField";

interface StringControlProps {
	value: string;
	label: string;
	onChange: (value: string) => Promise<boolean>;
}

export default function StringControl({
	value,
	label,
	onChange,
}: StringControlProps) {
	const field = useEditableField({
		value,
		parse: (draft) => draft,
		onCommit: onChange,
	});
	return (
		<TextField.Root size="1" aria-label={label} className="w-40" {...field} />
	);
}
