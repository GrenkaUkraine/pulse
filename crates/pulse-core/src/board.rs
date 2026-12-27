use crate::project::PinMode;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoardDefinition {
    pub id: String,
    pub name: String,
    pub target: BoardTarget,
    pub serial: BoardSerial,
    pub features: Vec<String>,
    pub pins: Vec<BoardPin>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BoardSerial {
    pub baud_rate: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoardTarget {
    pub backend: String,
    pub fqbn: String,
    pub platformio: PlatformioTarget,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlatformioTarget {
    pub platform: String,
    pub board: String,
    pub framework: String,
    #[serde(default)]
    pub libraries: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BoardPin {
    pub id: String,
    pub label: String,
    pub number: u16,
    pub code: String,
    pub capabilities: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct PinRequirements {
    pub capabilities: Vec<String>,
    pub modes: Vec<PinMode>,
}

impl BoardDefinition {
    pub fn pin(&self, id: &str) -> Option<&BoardPin> {
        self.pins.iter().find(|pin| pin.id == id)
    }
}

impl BoardPin {
    pub fn supports_mode(&self, mode: PinMode) -> bool {
        mode.capability()
            .is_none_or(|capability| self.capabilities.iter().any(|value| value == capability))
    }
}

impl PinRequirements {
    pub fn matches(&self, pin: &BoardPin, mode: PinMode) -> bool {
        mode != PinMode::Unused
            && pin.supports_mode(mode)
            && (self.modes.is_empty() || self.modes.contains(&mode))
            && self
                .capabilities
                .iter()
                .all(|required| pin.capabilities.contains(required))
    }
}

pub fn arduino_uno() -> &'static BoardDefinition {
    static BOARD: OnceLock<BoardDefinition> = OnceLock::new();
    BOARD.get_or_init(|| {
        serde_json::from_str(include_str!("../boards/arduino-uno.json"))
            .expect("valid built-in Arduino Uno definition")
    })
}

pub fn find(id: &str) -> Option<&'static BoardDefinition> {
    let board = arduino_uno();
    (board.id == id).then_some(board)
}
