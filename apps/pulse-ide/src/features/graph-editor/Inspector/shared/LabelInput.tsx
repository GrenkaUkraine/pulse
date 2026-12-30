import { TextField } from "@radix-ui/themes";
import { useEditableField } from "../../../project/useEditableField";

export default function LabelInput({
	value,
	onCommit,
}: {
	value: string;
	onCommit: (value: string) => Promise<boolean>;
}) {
	const field = useEditableField({ value, parse: (draft) => draft, onCommit });
	return <TextField.Root size="1" aria-label="Label" {...field} />;
}
