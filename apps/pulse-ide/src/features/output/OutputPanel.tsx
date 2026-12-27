import PanelContainer from "../../shared/ui/PanelContainer.tsx";
import BuildPanel from "../build/BuildPanel";

export default function OutputPanel() {
	return (
		<PanelContainer
			hasGap={false}
			hasPadding={false}
			className="min-h-0 min-w-0 overflow-hidden"
		>
			<BuildPanel />
		</PanelContainer>
	);
}
