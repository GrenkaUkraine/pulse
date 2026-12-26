import { Select, TextField } from "@radix-ui/themes";
import { useId } from "react";

interface ProjectTargetFieldsProps {
	boardId: string;
	onBoardChange: (boardId: string) => void;
}

export default function ProjectTargetFields({
	boardId,
	onBoardChange,
}: ProjectTargetFieldsProps) {
	const id = useId();

	return (
		<div className="flex flex-col gap-ui-3 border-t border-ui-border pt-ui-4">
			<span className="text-sm font-medium">Target</span>
			<div className="grid grid-cols-1 gap-ui-4 sm:grid-cols-2">
				<div className="flex min-w-0 flex-col gap-ui-2">
					<label htmlFor={`${id}-board`} className="text-xs text-ui-muted">
						Board
					</label>
					<Select.Root value={boardId} onValueChange={onBoardChange}>
						<Select.Trigger id={`${id}-board`} className="w-full" />
						<Select.Content position="popper">
							<Select.Item value="arduino.uno">Arduino Uno</Select.Item>
						</Select.Content>
					</Select.Root>
				</div>
				<div className="flex min-w-0 flex-col gap-ui-2">
					<label htmlFor={`${id}-framework`} className="text-xs text-ui-muted">
						Framework
					</label>
					<TextField.Root id={`${id}-framework`} value="Arduino" readOnly />
				</div>
			</div>
		</div>
	);
}
