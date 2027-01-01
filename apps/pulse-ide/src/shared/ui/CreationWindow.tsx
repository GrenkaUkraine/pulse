import { Button, Heading, Text } from "@radix-ui/themes";
import type { ReactNode } from "react";

export default function CreationWindow({
	title,
	description,
	children,
	submitLabel,
	cancelLabel = "Cancel",
	busy,
	submitDisabled,
	onSubmit,
	onCancel,
}: {
	title: string;
	description?: string;
	children: ReactNode;
	submitLabel: string;
	cancelLabel?: string;
	busy: boolean;
	submitDisabled: boolean;
	onSubmit: () => void;
	onCancel: () => void;
}) {
	return (
		<main className="flex h-screen flex-col overflow-hidden bg-ui-panel text-ui-foreground">
			<form
				className="flex min-h-0 flex-1 flex-col"
				onSubmit={(event) => {
					event.preventDefault();
					onSubmit();
				}}
			>
				<fieldset
					disabled={busy}
					className="flex min-h-0 min-w-0 flex-1 flex-col gap-ui-4 overflow-y-auto p-ui-4"
				>
					<div className="flex flex-col gap-ui-2">
						<Heading size="4">{title}</Heading>
						{description && (
							<Text size="2" color="gray">
								{description}
							</Text>
						)}
					</div>
					{children}
				</fieldset>
				<div className="flex shrink-0 justify-end gap-ui-3 border-t border-ui-border p-ui-4">
					<Button
						type="button"
						variant="soft"
						color="gray"
						onClick={onCancel}
						disabled={busy}
					>
						{cancelLabel}
					</Button>
					<Button type="submit" disabled={busy || submitDisabled}>
						{submitLabel}
					</Button>
				</div>
			</form>
		</main>
	);
}
