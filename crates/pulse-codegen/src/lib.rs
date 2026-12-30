pub mod call;
pub mod expression;
pub mod module;
pub mod registry;

use serde::Deserialize;
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CodegenSpec {
    #[serde(rename = "use")]
    pub provider: String,
    pub config: serde_json::Value,
}
