import BooleanControl from "./controls/BooleanControl";
import NumberControl from "./controls/NumberControl";
import PinControl, { type PinOption } from "./controls/PinControl";
import StringControl from "./controls/StringControl";
import type { NodePinDefinition, PinValue } from "./node.types";

interface NodePinControlProps {
	pin: NodePinDefinition;
	value: PinValue | undefined;
	pinOptions: PinOption[];
	onChange: (value: PinValue) => Promise<boolean>;
}

export default function NodePinControl({
	pin,
	value,
	pinOptions,
	onChange,
}: NodePinControlProps) {
	const label = pin.title ?? pin.id;
	if (pin.dataType === "execution") return null;
	if (pin.dataType === "pin") {
		const requirements = pin.pinRequirements;
		const options = pinOptions.filter(
			(option) =>
				!requirements ||
				((requirements.modes.length === 0 ||
					requirements.modes.includes(option.mode)) &&
					requirements.capabilities.every((capability) =>
						option.capabilities.includes(capability),
					)),
		);
		return (
			<PinControl
				label={label}
				value={
					typeof value === "object" && "pin" in value ? value.pin : undefined
				}
				options={options}
				onChange={(pin) => onChange({ pin })}
			/>
		);
	}
	switch (pin.dataType) {
		case "boolean":
			return (
				<BooleanControl
					label={label}
					value={typeof value === "boolean" ? value : false}
					onChange={onChange}
				/>
			);
		case "int":
			return (
				<NumberControl
					label={label}
					integer
					value={typeof value === "object" && "int" in value ? value.int : "0"}
					parse={parseInt64}
					onChange={(int) => onChange({ int })}
				/>
			);
		case "float": {
			const current =
				typeof value === "number"
					? value
					: typeof value === "object" && "int" in value
						? value.int
						: 0;
			return (
				<NumberControl
					label={label}
					integer={false}
					value={current}
					parse={(draft) => {
						const text = draft.trim();
						if (!text) return;
						if (text === current) return current;
						const parsed = Number(text);
						if (Number.isFinite(parsed)) return parsed;
					}}
					onChange={(parsed) =>
						typeof parsed === "number"
							? onChange(parsed)
							: Promise.resolve(true)
					}
				/>
			);
		}
		case "string":
			return (
				<StringControl
					label={label}
					value={typeof value === "string" ? value : ""}
					onChange={onChange}
				/>
			);
	}
}

function parseInt64(draft: string): string | undefined {
	const text = draft.trim();
	if (!/^[+-]?\d+$/.test(text)) return;
	const value = BigInt(text);
	if (value >= -(2n ** 63n) && value <= 2n ** 63n - 1n) return String(value);
}
