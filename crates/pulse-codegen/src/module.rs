use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Type {
    Int64,
    #[serde(rename = "int64_array")]
    Int64Array,
    Boolean,
    Float,
    String,
    Pin,
    Void,
}
impl Type {
    pub fn cpp(self) -> &'static str {
        match self {
            Self::Int64 => "int64_t",
            Self::Int64Array => "pulse::Int64Array",
            Self::Boolean => "bool",
            Self::Float => "double",
            Self::String => "String",
            Self::Pin => "uint8_t",
            Self::Void => "void",
        }
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Effects {
    Pure,
    ReadState,
    Io,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Parameter {
    pub name: String,
    #[serde(rename = "type")]
    pub data_type: Type,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Function {
    pub symbol: String,
    pub parameters: Vec<Parameter>,
    pub returns: Type,
    pub effects: Effects,
    #[serde(skip)]
    pub module: String,
}
#[derive(Clone, Debug, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Module {
    pub id: String,
    pub backend: Option<String>,
    #[serde(default)]
    pub headers: Vec<String>,
    #[serde(default)]
    pub sources: Vec<String>,
    pub generated_header: Option<String>,
    #[serde(default)]
    pub header_files: BTreeMap<String, String>,
    #[serde(default)]
    pub libraries: Vec<String>,
    #[serde(default)]
    pub dependencies: Vec<String>,
    #[serde(default)]
    pub exports: BTreeMap<String, Function>,
    #[serde(skip)]
    pub assets: BTreeMap<String, String>,
}
#[derive(Default, Debug)]
pub struct ModuleFiles {
    pub files: BTreeMap<String, String>,
    pub headers: BTreeSet<String>,
    pub libraries: BTreeSet<String>,
}
pub fn valid_identifier(id: &str) -> bool {
    !id.is_empty()
        && id
            .bytes()
            .enumerate()
            .all(|(i, c)| c == b'_' || c.is_ascii_alphabetic() || (i > 0 && c.is_ascii_digit()))
}
pub fn valid_path(path: &str) -> bool {
    !path.is_empty()
        && !path.contains(['\\', ':', '\n', '\r', '"', '<', '>'])
        && path
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}
impl Module {
    pub fn validate(&self) -> Result<(), String> {
        if !self.id.split('.').all(valid_identifier) {
            return Err("Invalid C++ module ID".to_owned());
        }
        for header in &self.headers {
            if !valid_path(header) {
                return Err(format!("Invalid module header: {header}"));
            }
        }
        if let Some(header) = &self.generated_header
            && (!valid_path(header) || !header.starts_with("pulse/"))
        {
            return Err("Generated headers must be inside pulse/".to_owned());
        }
        for (header, asset) in &self.header_files {
            if !valid_path(header)
                || !header.starts_with("pulse/")
                || !valid_path(asset)
                || !self.assets.contains_key(asset)
            {
                return Err("Invalid or missing module header asset".to_owned());
            }
        }
        for source in &self.sources {
            if !valid_path(source) || !source.ends_with(".cpp") || !self.assets.contains_key(source)
            {
                return Err(format!("Missing or invalid source: {source}"));
            }
        }
        if self
            .libraries
            .iter()
            .any(|library| library.trim().is_empty() || library.contains(['\n', '\r']))
        {
            return Err("Invalid library dependency".to_owned());
        }
        for (name, function) in &self.exports {
            if !valid_identifier(name) || !function.symbol.split("::").all(valid_identifier) {
                return Err("Invalid C++ function name".to_owned());
            }
            if function.returns == Type::Int64Array {
                return Err("Array views cannot be returned from C++ functions".to_owned());
            }
            let mut parameters = BTreeSet::new();
            if function.parameters.iter().any(|param| {
                !valid_identifier(&param.name)
                    || !parameters.insert(&param.name)
                    || param.data_type == Type::Void
            }) {
                return Err("Invalid C++ function parameters".to_owned());
            }
        }
        Ok(())
    }
    pub fn uses_arrays(&self) -> bool {
        self.exports.values().any(|function| {
            function
                .parameters
                .iter()
                .any(|param| param.data_type == Type::Int64Array)
        })
    }
    pub fn generated_header_source(&self) -> String {
        let mut result = "#pragma once\n#include <stdint.h>\n".to_owned();
        if self.exports.values().any(|function| {
            function.returns == Type::String
                || function
                    .parameters
                    .iter()
                    .any(|param| param.data_type == Type::String)
        }) {
            result.push_str("#include <Arduino.h>\n");
        }
        if self.uses_arrays() {
            result.push_str("#include <pulse/array.h>\n");
        }
        result.push('\n');
        for function in self.exports.values() {
            let parts: Vec<_> = function.symbol.split("::").collect();
            for namespace in &parts[..parts.len() - 1] {
                result.push_str(&format!("namespace {namespace} {{\n"));
            }
            let params = function
                .parameters
                .iter()
                .map(|param| format!("{} {}", param.data_type.cpp(), param.name))
                .collect::<Vec<_>>()
                .join(", ");
            result.push_str(&format!(
                "{} {}({params});\n",
                function.returns.cpp(),
                parts.last().unwrap()
            ));
            for _ in &parts[..parts.len() - 1] {
                result.push_str("}\n");
            }
        }
        result
    }
}

pub const ARRAY_HEADER: &str = "#pragma once
#include <stddef.h>
#include <stdint.h>

namespace pulse {
    struct Int64Array {
        const int64_t* data;
        size_t size;
    };

    template <size_t N>
    struct Int64Values {
        int64_t data[N];

        operator Int64Array() const {
            return {data, N};
        }
    };
}
";
