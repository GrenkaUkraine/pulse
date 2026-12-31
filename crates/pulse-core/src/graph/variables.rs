use super::Graph;
use crate::{
    connection::Connection,
    error::Error,
    node::Node,
    variable::{Variable, parse_type},
};
use uuid::Uuid;

impl Graph {
    pub fn variables(&self) -> &[Variable] {
        &self.variables
    }

    pub fn variable(&self, id: Uuid) -> Option<&Variable> {
        self.variables.iter().find(|variable| variable.id() == id)
    }

    pub fn add_variable(&mut self, variable: Variable) -> Result<(), Error> {
        if self.variable(variable.id()).is_some() {
            return Err(Error::DuplicateId(variable.id().to_string()));
        }
        if self
            .variables
            .iter()
            .any(|item| item.name() == variable.name())
        {
            return Err(Error::InvalidVariable(
                "A variable with this name already exists".to_owned(),
            ));
        }
        self.variables.push(variable);
        Ok(())
    }

    pub fn update_variable(&mut self, variable: Variable) -> Result<(), Error> {
        let index = self
            .variables
            .iter()
            .position(|item| item.id() == variable.id())
            .ok_or(Error::VariableNotFound(variable.id()))?;
        if self
            .variables
            .iter()
            .any(|item| item.id() != variable.id() && item.name() == variable.name())
        {
            return Err(Error::InvalidVariable(
                "A variable with this name already exists".to_owned(),
            ));
        }
        if !variable.storage().allows_set()
            && self.nodes.values().any(|node| {
                node.variable_id() == Some(variable.id())
                    && parse_type(node.node_type())
                        .is_some_and(|(operation, _)| !variable.allows_operation(operation))
            })
        {
            return Err(Error::InvalidVariable(
                "Remove Setter nodes before changing to read-only storage".to_owned(),
            ));
        }
        let changed_type = self.variables[index].data_type() != variable.data_type();
        if changed_type {
            let ids: Vec<_> = self
                .nodes
                .values()
                .filter(|node| node.variable_id() == Some(variable.id()))
                .map(Node::id)
                .collect();
            for id in ids {
                let old = &self.nodes[&id];
                let (operation, _) = parse_type(old.node_type())
                    .ok_or_else(|| Error::InvalidVariable("Invalid variable node".to_owned()))?;
                let mut node = variable
                    .instantiate(operation, old.position().clone())?
                    .with_id(id);
                node.set_label(old.label().map(str::to_owned))?;
                node.set_enabled(old.enabled());
                node.lock_ports();
                self.nodes.insert(id, node);
            }
            let invalid: Vec<_> = self
                .connections
                .values()
                .filter(|connection| {
                    self.nodes[&connection.from_node()]
                        .get_port(connection.from_port())
                        .zip(self.nodes[&connection.to_node()].get_port(connection.to_port()))
                        .is_none_or(|(source, target)| {
                            source.kind() != target.kind()
                                || source.data_type() != target.data_type()
                        })
                })
                .map(Connection::id)
                .collect();
            for id in invalid {
                self.disconnect(id);
            }
        }
        self.variables[index] = variable;
        Ok(())
    }

    pub fn rebind_variable_node(&mut self, node_id: Uuid, variable_id: Uuid) -> Result<(), Error> {
        let node = self
            .get_node(node_id)
            .ok_or(Error::NodeNotFound(node_id))?
            .clone()
            .with_variable(variable_id);
        self.validate_variable_node(&node)?;
        self.nodes.insert(node_id, node);
        Ok(())
    }

    pub fn remove_variable(&mut self, id: Uuid) -> Result<(), Error> {
        if self.variable(id).is_none() {
            return Err(Error::VariableNotFound(id));
        }
        let ids: Vec<_> = self
            .nodes
            .values()
            .filter(|node| node.variable_id() == Some(id))
            .map(Node::id)
            .collect();
        for id in ids {
            self.remove_node(id);
        }
        self.variables.retain(|variable| variable.id() != id);
        Ok(())
    }

    pub(super) fn validate_variable_node(&self, node: &Node) -> Result<(), Error> {
        match (parse_type(node.node_type()), node.variable_id()) {
            (Some((operation, data_type)), Some(id)) => {
                let variable = self.variable(id).ok_or(Error::VariableNotFound(id))?;
                let expected = crate::variable::ports(data_type, operation);
                if !variable.allows_operation(operation)
                    || variable.data_type() != data_type
                    || node.port_count() != expected.len()
                    || expected
                        .iter()
                        .any(|port| node.get_port(port.id()) != Some(port))
                {
                    return Err(Error::InvalidVariable(
                        "Variable node does not match its variable".to_owned(),
                    ));
                }
                Ok(())
            }
            (None, None) if !node.node_type().starts_with("variable.") => Ok(()),
            _ => Err(Error::InvalidVariable(
                "Invalid variable reference".to_owned(),
            )),
        }
    }
}
