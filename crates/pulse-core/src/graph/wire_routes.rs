use super::Graph;
use crate::{connection::WirePoint, error::Error, node::NodePosition};
use uuid::Uuid;

impl Graph {
    pub fn insert_wire_point(
        &mut self,
        edge_id: Uuid,
        index: usize,
        position: NodePosition,
    ) -> Result<(), Error> {
        position.validate()?;
        let edge = self
            .get_connection(edge_id)
            .ok_or(Error::ConnectionNotFound(edge_id))?;
        if index > edge.route().len() {
            return Err(Error::InvalidWireRoute);
        }
        // All routes to the next point share this segment.
        let next_point = edge.route().get(index).map(|point| point.id);
        let point = WirePoint {
            id: Uuid::new_v4(),
            position,
        };
        for edge in self.connections.values_mut() {
            if edge.id() == edge_id
                || next_point
                    .is_some_and(|id| edge.route().get(index).is_some_and(|next| next.id == id))
            {
                edge.route.insert(index, point.clone());
            }
        }
        Ok(())
    }

    pub fn move_wire_point(&mut self, point_id: Uuid, position: NodePosition) -> Result<(), Error> {
        position.validate()?;
        let mut found = false;
        for point in self
            .connections
            .values_mut()
            .flat_map(|edge| &mut edge.route)
        {
            if point.id == point_id {
                point.position = position.clone();
                found = true;
            }
        }
        if found {
            Ok(())
        } else {
            Err(Error::WirePointNotFound(point_id))
        }
    }

    pub fn remove_wire_point(&mut self, point_id: Uuid) {
        for edge in self.connections.values_mut() {
            edge.route.retain(|point| point.id != point_id);
        }
    }

    pub fn branch_wire(
        &mut self,
        edge_id: Uuid,
        point_id: Uuid,
        target: Uuid,
        target_port: &str,
    ) -> Result<Uuid, Error> {
        let edge = self
            .get_connection(edge_id)
            .ok_or(Error::ConnectionNotFound(edge_id))?;
        let index = edge
            .route()
            .iter()
            .position(|point| point.id == point_id)
            .ok_or(Error::WirePointNotFound(point_id))?;
        self.connect_with_route(
            Uuid::new_v4(),
            edge.from_node(),
            &edge.from_port().to_owned(),
            target,
            target_port,
            edge.route()[..=index].to_vec(),
        )
    }
}
