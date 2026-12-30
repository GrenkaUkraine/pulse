use crate::{
    catalog::CatalogError,
    codegen::{self, Codegen},
    definition::{
        ControlKind, DefaultValue, IntegerRange, NodeCategory, NodeDefinition, NodeKind,
        PortDefinition,
    },
    requirements::NodeRequirements,
};
use pulse_core::{
    board::PinRequirements,
    port::{DataType, Port, PortDirection, PortKind},
};
use serde::{Deserialize, Deserializer};
use std::collections::HashSet;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct NodeData {
    id: String,
    title: String,
    #[serde(default)]
    description: String,
    category: String,
    kind: NodeKind,
    #[serde(default = "default_icon")]
    icon: String,
    #[serde(default)]
    order: u32,
    pins: Vec<PortData>,
    #[serde(default)]
    pin_groups: Vec<crate::pin_groups::PinGroupDefinition>,
    requirements: Option<NodeRequirements>,
    codegen: Codegen,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct PortData {
    id: String,
    title: Option<String>,
    direction: String,
    data_type: String,
    #[serde(default, deserialize_with = "deserialize_value")]
    default_value: Option<DefaultValue>,
    control: Option<ControlKind>,
    show_control: Option<bool>,
    #[serde(default, deserialize_with = "deserialize_limit")]
    max_connections: Option<Option<usize>>,
    pin_requirements: Option<PinRequirements>,
    range: Option<IntegerRange>,
}

fn default_icon() -> String {
    "cube".to_owned()
}

fn deserialize_limit<'de, D>(deserializer: D) -> Result<Option<Option<usize>>, D::Error>
where
    D: Deserializer<'de>,
{
    Option::<usize>::deserialize(deserializer).map(Some)
}

fn deserialize_value<'de, D>(deserializer: D) -> Result<Option<DefaultValue>, D::Error>
where
    D: Deserializer<'de>,
{
    DefaultValue::deserialize(deserializer).map(Some)
}

pub fn load(
    categories: &str,
    nodes: &[(&str, &str)],
    templates: &[(&str, &str)],
) -> Result<Vec<NodeDefinition>, CatalogError> {
    let invalid = |path: &str, message: String| CatalogError::InvalidFile {
        path: path.to_owned(),
        message,
    };
    let categories: Vec<NodeCategory> = serde_json::from_str(categories)
        .map_err(|error| invalid("categories.json", error.to_string()))?;
    let mut category_ids = HashSet::new();
    for category in &categories {
        if category.id.trim().is_empty() || category.title.trim().is_empty() {
            return Err(invalid(
                "categories.json",
                "category ID and title must not be empty".to_owned(),
            ));
        }
        if !category_ids.insert(&category.id) {
            return Err(invalid(
                "categories.json",
                format!("duplicate category ID: {}", category.id),
            ));
        }
    }
    let mut template_paths = HashSet::new();
    for (path, _) in templates {
        if !path.starts_with("templates/")
            || path.split('/').any(|part| part == ".." || part.is_empty())
            || path.contains('\\')
            || !template_paths.insert(path)
        {
            return Err(invalid(
                path,
                "invalid or duplicate template path".to_owned(),
            ));
        }
    }
    let mut definitions = Vec::new();
    let mut ids = HashSet::new();
    for (path, source) in nodes {
        let data: NodeData =
            serde_json::from_str(source).map_err(|error| invalid(path, error.to_string()))?;
        if data.id.trim().is_empty() || data.title.trim().is_empty() || data.icon.trim().is_empty()
        {
            return Err(invalid(
                path,
                "node ID, title and icon must not be empty".to_owned(),
            ));
        }
        if !ids.insert(data.id.clone()) {
            return Err(invalid(path, format!("duplicate node ID: {}", data.id)));
        }
        let category = categories
            .iter()
            .find(|category| category.id == data.category)
            .ok_or_else(|| invalid(path, format!("unknown category: {}", data.category)))?;
        let mut port_ids = HashSet::new();
        let mut ports = Vec::new();
        for port in data.pins {
            if !port_ids.insert(port.id.clone()) {
                return Err(invalid(path, format!("duplicate port ID: {}", port.id)));
            }
            let id = port.id.clone();
            ports.push(
                parse_port(port)
                    .map_err(|message| invalid(path, format!("port {id}: {message}")))?,
            );
        }
        if let Some(requirements) = &data.requirements
            && requirements
                .backends
                .iter()
                .chain(&requirements.features.all)
                .chain(&requirements.features.any)
                .any(|value| value.trim().is_empty())
        {
            return Err(invalid(
                path,
                "requirements must not contain empty names".to_owned(),
            ));
        }
        let definition = NodeDefinition {
            id: data.id,
            display_name: data.title,
            description: data.description,
            category: category.clone(),
            kind: data.kind,
            icon: data.icon,
            order: data.order,
            ports,
            pin_groups: data.pin_groups,
            requirements: data.requirements,
            codegen: data.codegen,
        };
        let mut groups = HashSet::new();
        for group in &definition.pin_groups {
            group.validate().map_err(|message| invalid(path, message))?;
            if !groups.insert(&group.id) {
                return Err(invalid(path, "Duplicate pin group".to_owned()));
            }
        }
        let resolved = definition
            .resolve(&definition.initial_groups())
            .map_err(|message| invalid(path, message))?;
        codegen::validate(&resolved, templates).map_err(|message| invalid(path, message))?;
        definitions.push(definition);
    }
    definitions.sort_by_key(|node| {
        (
            categories
                .iter()
                .position(|category| category.id == node.category.id)
                .unwrap(),
            node.order,
            node.id.clone(),
        )
    });
    Ok(definitions)
}

fn parse_port(data: PortData) -> Result<PortDefinition, String> {
    let direction = match data.direction.as_str() {
        "input" => PortDirection::Input,
        "output" => PortDirection::Output,
        value => return Err(format!("unknown direction: {value}")),
    };
    let (kind, data_type, control) = match data.data_type.as_str() {
        "execution" => (PortKind::Execution, None, None),
        "boolean" => (
            PortKind::Data,
            Some(DataType::Bool),
            Some(ControlKind::Checkbox),
        ),
        "int" => (
            PortKind::Data,
            Some(DataType::Int),
            Some(ControlKind::Integer),
        ),
        "float" => (
            PortKind::Data,
            Some(DataType::Float),
            Some(ControlKind::Decimal),
        ),
        "string" => (
            PortKind::Data,
            Some(DataType::String),
            Some(ControlKind::Text),
        ),
        "pin" => (PortKind::Data, Some(DataType::Pin), Some(ControlKind::Pin)),
        value => return Err(format!("unknown data type: {value}")),
    };
    if data.control.is_some_and(|value| Some(value) != control) {
        return Err("control does not match the port type".to_owned());
    }
    if kind == PortKind::Execution
        && (data.show_control == Some(true) || data.default_value.is_some())
    {
        return Err("execution ports cannot have controls or values".to_owned());
    }
    if data.pin_requirements.is_some() && data_type != Some(DataType::Pin) {
        return Err("pinRequirements requires a Pin port".to_owned());
    }
    if data.pin_requirements.as_ref().is_some_and(|requirements| {
        requirements
            .capabilities
            .iter()
            .any(|value| value.trim().is_empty())
    }) {
        return Err("capabilities must not contain empty names".to_owned());
    }
    if data.default_value.as_ref().is_some_and(|value| {
        !data_type
            .as_ref()
            .is_some_and(|data_type| value.matches(data_type))
    }) {
        return Err("defaultValue does not match the port type".to_owned());
    }
    if data.range.as_ref().is_some_and(|range| {
        data_type != Some(DataType::Int)
            || direction != PortDirection::Input
            || range.min > range.max
    }) {
        return Err("range requires an integer input and min <= max".to_owned());
    }
    let port = Port::new(&data.id, kind.clone(), direction.clone(), data_type.clone())
        .map_err(|error| error.to_string())?;
    Ok(PortDefinition {
        id: data.id,
        title: data.title,
        show_control: data
            .show_control
            .unwrap_or(kind == PortKind::Data && direction == PortDirection::Input),
        max_connections: data.max_connections.unwrap_or(port.max_connections()),
        kind,
        direction,
        data_type,
        default_value: data.default_value,
        control,
        pin_requirements: data.pin_requirements,
        range: data.range,
    })
}
