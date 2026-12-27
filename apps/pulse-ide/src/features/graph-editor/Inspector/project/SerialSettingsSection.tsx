import { Select } from "@radix-ui/themes";
import { baudRates } from "../../../serial-monitor/serial-monitor.store";
import { useGraphStore } from "../../graph.store";
import InspectorSection from "../shared/InspectorSection";
import PropertyRow from "../shared/PropertyRow";

export default function SerialSettingsSection({ search }: { search: string }) {
	const project = useGraphStore((state) => state.project);
	const mutate = useGraphStore((state) => state.mutate);
	if (
		!project ||
		!["serial", "monitor", "baud rate", "speed"].some((value) =>
			value.includes(search),
		)
	)
		return null;
	const rates =
		project.serialBaudRate && !baudRates.includes(project.serialBaudRate)
			? [...baudRates, project.serialBaudRate].sort((a, b) => a - b)
			: baudRates;
	return (
		<InspectorSection title="Serial" defaultOpen forceOpen={search !== ""}>
			<PropertyRow title="Baud rate">
				<Select.Root
					size="1"
					value={String(project.serialBaudRate ?? "default")}
					onValueChange={(value) => {
						void mutate({
							type: "setSerialBaudRate",
							baudRate: value === "default" ? null : Number(value),
						});
					}}
				>
					<Select.Trigger aria-label="Serial baud rate" className="w-full" />
					<Select.Content>
						<Select.Item value="default">
							Board default ({project.defaultSerialBaudRate})
						</Select.Item>
						<Select.Separator />
						{rates.map((rate) => (
							<Select.Item key={rate} value={String(rate)}>
								{rate}
							</Select.Item>
						))}
					</Select.Content>
				</Select.Root>
			</PropertyRow>
		</InspectorSection>
	);
}
