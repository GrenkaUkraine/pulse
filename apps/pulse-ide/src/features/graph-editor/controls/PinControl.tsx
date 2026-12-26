import { Select } from "@radix-ui/themes";
import type { PinMode } from "../../project/project.types";

export interface PinOption {
	value: string;
	mode: PinMode;
	capabilities: string[];
	label: string;
}

interface PinControlProps {
	value: string | undefined;
	label: string;
	options: PinOption[];
	onChange: (value: string) => void;
}

export default function PinControl({
	value,
	label,
	options,
	onChange,
}: PinControlProps) {
	const selected = options.find((option) => option.value === value);
	return (
		<Select.Root
			size="1"
			value={selected?.value ?? ""}
			onValueChange={onChange}
		>
			<Select.Trigger
				aria-label={label}
				disabled={options.length === 0}
				placeholder={options.length === 0 ? "No compatible pins" : "Select pin"}
			>
				{selected?.label ??
					(value === undefined ? undefined : `Pin ${value} · Unavailable`)}
			</Select.Trigger>
			<Select.Content>
				{options.map((option) => (
					<Select.Item key={option.value} value={option.value}>
						{option.label}
					</Select.Item>
				))}
			</Select.Content>
		</Select.Root>
	);
}
