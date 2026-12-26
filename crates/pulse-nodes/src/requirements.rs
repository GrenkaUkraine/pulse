use pulse_core::board::BoardDefinition;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct FeatureRequirements {
    #[serde(default)]
    pub all: Vec<String>,
    #[serde(default)]
    pub any: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct NodeRequirements {
    #[serde(default)]
    pub backends: Vec<String>,
    #[serde(default)]
    pub features: FeatureRequirements,
}

impl NodeRequirements {
    pub fn matches(&self, board: &BoardDefinition) -> bool {
        (self.backends.is_empty() || self.backends.contains(&board.target.backend))
            && self
                .features
                .all
                .iter()
                .all(|feature| board.features.contains(feature))
            && (self.features.any.is_empty()
                || self
                    .features
                    .any
                    .iter()
                    .any(|feature| board.features.contains(feature)))
    }
}
