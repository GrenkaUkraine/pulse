import { TextField } from "@radix-ui/themes";
import type { BoardPin } from "../../../project/project.types";
import { useEditableField } from "../../../project/useEditableField";
import { useGraphStore } from "../../graph.store";

export default function PinNameInput({ pin }: { pin: BoardPin }) {
	const name = pin.name ?? "";
	const mutate = useGraphStore((state) => state.mutate);
	const field = useEditableField({
		value: name,
		parse: (draft) => draft.trim(),
		onCommit: (value) =>
			mutate({ type: "setPinName", pin: pin.id, name: value }),
	});
	return (
		<TextField.Root
			size="1"
			aria-label={`${pin.label} name`}
			placeholder="Optional name"
			{...field}
		/>
	);
}
