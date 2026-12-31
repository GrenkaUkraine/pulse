use crate::{graph::GraphState, ipc_value::IpcValue};
use pulse_core::{
    board::PinRequirements,
    port::{DataType, PortDirection, PortKind},
};
use pulse_nodes::{
    catalog,
    definition::{ControlKind, DefaultValue, NodeKind, PortDefinition},
    pin_groups::PinGroupDefinition,
    requirements::NodeRequirements,
};
use serde::Serialize;
use tauri::State;

#[derive(Serialize)]
pub(crate) struct CatalogEntry {
    id: String,
    title: String,
    description: String,
    icon: String,
    category: CatalogCategory,
    pins: Vec<CatalogPin>,
    #[serde(rename = "pinGroups")]
    pin_groups: Vec<CatalogPinGroup>,
    kind: NodeKind,
    #[serde(skip_serializing_if = "Option::is_none")]
    requirements: Option<NodeRequirements>,
}

#[derive(Serialize)]
pub(crate) struct CatalogCategory {
    id: String,
    title: String,
}

#[derive(Serialize)]
struct CatalogPinGroup(#[serde(with = "IpcPinGroup")] PinGroupDefinition);

#[derive(Serialize)]
#[serde(remote = "PinGroupDefinition", rename_all = "camelCase")]
struct IpcPinGroup {
    id: String,
    direction: String,
    data_type: String,
    initial_count: usize,
    min_count: usize,
    max_count: Option<usize>,
    initial_ids: Vec<String>,
    title_template: String,
    #[serde(serialize_with = "serialize_default")]
    default_value: DefaultValue,
    show_control: bool,
}

fn serialize_default<S: serde::Serializer>(
    value: &DefaultValue,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    IpcValue::from(value.clone()).serialize(serializer)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CatalogPin {
    id: String,
    direction: &'static str,
    data_type: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    control: Option<ControlKind>,
    show_control: bool,
    max_connections: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    default_value: Option<IpcValue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pin_requirements: Option<PinRequirements>,
}

impl From<PortDefinition> for CatalogPin {
    fn from(port: PortDefinition) -> Self {
        let data_type = match (port.kind, port.data_type) {
            (PortKind::Execution, _) => "execution",
            (PortKind::Data, Some(DataType::Bool)) => "boolean",
            (PortKind::Data, Some(DataType::Int)) => "int",
            (PortKind::Data, Some(DataType::Pin)) => "pin",
            (PortKind::Data, Some(DataType::Float)) => "float",
            (PortKind::Data, Some(DataType::String)) => "string",
            (PortKind::Data, None) => {
                unreachable!("data port definitions must specify a data type")
            }
        };
        Self {
            id: port.id,
            direction: match port.direction {
                PortDirection::Input => "input",
                PortDirection::Output => "output",
            },
            data_type,
            title: port.title,
            control: port.control,
            show_control: port.show_control,
            max_connections: port.max_connections,
            default_value: port.default_value.map(Into::into),
            pin_requirements: port.pin_requirements,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct NodeCatalog {
    definitions: Vec<CatalogEntry>,
    data_types: &'static catalog::StandardTypes,
}

#[tauri::command]
pub(crate) fn get_node_catalog(state: State<'_, GraphState>) -> Result<NodeCatalog, String> {
    let board = state.board()?;
    let definitions = catalog::definitions()
        .filter(|definition| {
            definition
                .requirements
                .as_ref()
                .is_none_or(|requirements| requirements.matches(board))
        })
        .map(CatalogEntry::from)
        .collect();
    Ok(NodeCatalog {
        definitions,
        data_types: catalog::standard_types(),
    })
}

impl From<pulse_nodes::definition::NodeDefinition> for CatalogEntry {
    fn from(definition: pulse_nodes::definition::NodeDefinition) -> Self {
        Self {
            id: definition.id,
            title: definition.display_name,
            description: definition.description,
            icon: definition.icon,
            kind: definition.kind,
            requirements: definition.requirements,
            category: CatalogCategory {
                id: definition.category.id,
                title: definition.category.title,
            },
            pin_groups: definition
                .pin_groups
                .into_iter()
                .map(CatalogPinGroup)
                .collect(),
            pins: definition.ports.into_iter().map(CatalogPin::from).collect(),
        }
    }
}

pub(crate) fn variable_definitions(graph: &pulse_core::graph::Graph) -> Vec<CatalogEntry> {
    use pulse_core::variable::VariableOperation;
    let mut ids: Vec<_> = graph
        .variables()
        .iter()
        .flat_map(|variable| {
            [VariableOperation::Get, VariableOperation::Set]
                .into_iter()
                .filter(|operation| variable.allows_operation(*operation))
                .map(|operation| operation.type_id(variable.data_type()))
        })
        .collect();
    ids.sort();
    ids.dedup();
    ids.into_iter()
        .filter_map(|id| catalog::find(&id))
        .map(CatalogEntry::from)
        .collect()
}
