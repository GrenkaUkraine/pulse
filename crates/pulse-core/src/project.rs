mod folders;

pub use folders::{ProjectFolder, ProjectFolderSection};

use crate::{
    board::{self, BoardDefinition},
    error::Error,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PinMode {
    Unused,
    Input,
    Output,
    InputPullup,
}

impl PinMode {
    pub fn capability(self) -> Option<&'static str> {
        match self {
            Self::Unused => None,
            Self::Input => Some("digital.input"),
            Self::Output => Some("digital.output"),
            Self::InputPullup => Some("input.pullup"),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectSettings {
    board_id: String,
    pins: BTreeMap<String, ProjectPin>,
    #[serde(default)]
    serial_baud_rate: Option<u32>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    folders: Vec<ProjectFolder>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ProjectPin {
    pub mode: PinMode,
    pub name: Option<String>,
}

impl Default for ProjectSettings {
    fn default() -> Self {
        Self {
            board_id: board::arduino_uno().id.clone(),
            pins: BTreeMap::new(),
            serial_baud_rate: None,
            folders: Vec::new(),
        }
    }
}

impl ProjectSettings {
    pub fn new(board_id: &str) -> Result<Self, Error> {
        if board::find(board_id).is_none() {
            return Err(Error::UnknownBoard(board_id.to_owned()));
        }
        Ok(Self {
            board_id: board_id.to_owned(),
            pins: BTreeMap::new(),
            serial_baud_rate: None,
            folders: Vec::new(),
        })
    }

    pub fn serial_baud_rate(&self) -> Option<u32> {
        self.serial_baud_rate
    }

    pub fn resolved_serial_baud_rate(&self) -> u32 {
        self.serial_baud_rate
            .unwrap_or_else(|| self.board().expect("valid project board").serial.baud_rate)
    }

    pub fn set_serial_baud_rate(&mut self, baud_rate: Option<u32>) -> Result<(), Error> {
        if baud_rate == Some(0) {
            return Err(Error::InvalidBaudRate);
        }
        self.serial_baud_rate = baud_rate;
        Ok(())
    }

    pub fn board_id(&self) -> &str {
        &self.board_id
    }

    pub fn board(&self) -> Option<&'static BoardDefinition> {
        board::find(&self.board_id)
    }

    pub fn pins(&self) -> impl Iterator<Item = (&str, &ProjectPin)> {
        self.pins.iter().map(|(id, pin)| (id.as_str(), pin))
    }

    pub fn pin_mode(&self, pin: &str) -> Option<PinMode> {
        self.board()?.pin(pin)?;
        Some(
            self.pins
                .get(pin)
                .map_or(PinMode::Unused, |settings| settings.mode),
        )
    }

    pub fn pin_name(&self, pin: &str) -> Option<&str> {
        self.pins.get(pin)?.name.as_deref()
    }

    pub fn set_pin_name(&mut self, pin: &str, name: String) -> Result<(), Error> {
        self.check_pin(pin, PinMode::Unused)?;
        let name = name.trim();
        let settings = self.pins.entry(pin.to_owned()).or_insert(ProjectPin {
            mode: PinMode::Unused,
            name: None,
        });
        settings.name = (!name.is_empty()).then(|| name.to_owned());
        self.remove_unused(pin);
        Ok(())
    }

    pub fn set_pin_mode(&mut self, pin: &str, mode: PinMode) -> Result<(), Error> {
        self.check_pin(pin, mode)?;
        self.pins
            .entry(pin.to_owned())
            .or_insert(ProjectPin {
                mode: PinMode::Unused,
                name: None,
            })
            .mode = mode;
        self.remove_unused(pin);
        Ok(())
    }

    fn check_pin(&self, pin: &str, mode: PinMode) -> Result<(), Error> {
        let board = self
            .board()
            .ok_or_else(|| Error::UnknownBoard(self.board_id.clone()))?;
        let definition = board
            .pin(pin)
            .ok_or_else(|| Error::InvalidBoardPin(pin.to_owned()))?;
        if !definition.supports_mode(mode) {
            return Err(Error::UnsupportedPinMode {
                pin: pin.to_owned(),
                mode,
            });
        }
        Ok(())
    }

    fn remove_unused(&mut self, pin: &str) {
        if self
            .pins
            .get(pin)
            .is_some_and(|settings| settings.mode == PinMode::Unused && settings.name.is_none())
        {
            self.pins.remove(pin);
        }
    }

    pub(crate) fn validate(&self) -> Result<(), String> {
        if self.board().is_none() {
            return Err(Error::UnknownBoard(self.board_id.clone()).to_string());
        }
        if self.serial_baud_rate == Some(0) {
            return Err(Error::InvalidBaudRate.to_string());
        }
        folders::validate(&self.folders).map_err(|error| error.to_string())?;
        for (pin, settings) in &self.pins {
            self.check_pin(pin, settings.mode)
                .map_err(|error| error.to_string())?;
            if settings
                .name
                .as_ref()
                .is_some_and(|name| name.trim().is_empty())
                || (settings.mode == PinMode::Unused && settings.name.is_none())
            {
                return Err("invalid project pin settings".to_owned());
            }
        }
        Ok(())
    }
}
