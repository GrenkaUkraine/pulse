use pulse_core::graph::Graph;
use pulse_nodes::catalog;
use uuid::Uuid;

pub(super) fn edit_group_pin(
    graph: &mut Graph,
    node_id: Uuid,
    group_id: &str,
    removed: Option<&str>,
) -> Result<(), String> {
    let old = graph
        .get_node(node_id)
        .ok_or_else(|| "Node does not exist".to_owned())?;
    let definition = catalog::find(old.node_type())
        .ok_or_else(|| "Node definition is unavailable".to_owned())?;
    let group = definition
        .pin_groups
        .iter()
        .find(|group| group.id == group_id)
        .ok_or_else(|| "Unknown pin group".to_owned())?;
    let mut groups = if old.pin_groups().is_empty() {
        definition.initial_groups()
    } else {
        old.pin_groups().clone()
    };
    let pins = groups
        .get_mut(group_id)
        .ok_or_else(|| "Missing pin group".to_owned())?;
    if let Some(port) = removed {
        if pins.len() <= group.min_count {
            return Err("Cannot remove the minimum required inputs".to_owned());
        }
        let index = pins
            .iter()
            .position(|pin| pin.id == port)
            .ok_or_else(|| "Input does not belong to this group".to_owned())?;
        pins.remove(index);
    } else {
        if group.max_count.is_some_and(|max| pins.len() >= max) {
            return Err("Maximum number of inputs reached".to_owned());
        }
        pins.push(pulse_core::pin_group::InstancePin {
            id: Uuid::new_v4().to_string(),
            title: None,
        });
    }
    let mut replacement = definition
        .instantiate_groups(old.position().clone(), groups)
        .map_err(|error| error.to_string())?
        .with_id(node_id);
    replacement
        .set_label(old.label().map(str::to_owned))
        .map_err(|error| error.to_string())?;
    replacement.set_enabled(old.enabled());
    for (id, value) in old.values() {
        if replacement.get_port(id).is_some() {
            replacement
                .set_value(id, value.clone())
                .map_err(|error| error.to_string())?;
        }
    }
    graph
        .replace_node(replacement)
        .map_err(|error| error.to_string())
}
