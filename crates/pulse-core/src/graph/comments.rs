use super::Graph;
use crate::{error::Error, node::NodePosition};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use uuid::Uuid;

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct GraphComment {
    pub id: Uuid,
    pub title: String,
    pub position: NodePosition,
    pub width: f32,
    pub height: f32,
}

fn comment_title(title: &str) -> Result<String, Error> {
    let title = title.trim();
    if title.is_empty() {
        return Err(Error::Empty("Comment title".to_owned()));
    }
    Ok(title.to_owned())
}

fn validate_bounds(position: &NodePosition, width: f32, height: f32) -> Result<(), Error> {
    position.validate()?;
    if width <= 0.0
        || height <= 0.0
        || !(position.x + width).is_finite()
        || !(position.y + height).is_finite()
    {
        return Err(Error::InvalidCommentBounds);
    }
    Ok(())
}

impl Graph {
    pub fn comments(&self) -> &[GraphComment] {
        &self.comments
    }

    pub fn add_comment(&mut self, mut comment: GraphComment) -> Result<(), Error> {
        comment.title = comment_title(&comment.title)?;
        validate_bounds(&comment.position, comment.width, comment.height)?;
        if self.comments.iter().any(|item| item.id == comment.id) {
            return Err(Error::DuplicateId(comment.id.to_string()));
        }
        self.comments.push(comment);
        Ok(())
    }

    pub fn rename_comment(&mut self, id: Uuid, title: &str) -> Result<(), Error> {
        let title = comment_title(title)?;
        let comment = self
            .comments
            .iter_mut()
            .find(|comment| comment.id == id)
            .ok_or(Error::CommentNotFound(id))?;
        comment.title = title;
        Ok(())
    }

    pub fn resize_comment(&mut self, id: Uuid, width: f32, height: f32) -> Result<(), Error> {
        let comment = self
            .comments
            .iter_mut()
            .find(|comment| comment.id == id)
            .ok_or(Error::CommentNotFound(id))?;
        validate_bounds(&comment.position, width, height)?;
        comment.width = width;
        comment.height = height;
        Ok(())
    }

    pub fn move_comment(
        &mut self,
        id: Uuid,
        position: NodePosition,
        node_ids: &HashSet<Uuid>,
    ) -> Result<(), Error> {
        let comment = self
            .comments
            .iter_mut()
            .find(|comment| comment.id == id)
            .ok_or(Error::CommentNotFound(id))?;
        validate_bounds(&position, comment.width, comment.height)?;
        let dx = position.x - comment.position.x;
        let dy = position.y - comment.position.y;
        let mut moves = Vec::with_capacity(node_ids.len());
        for id in node_ids {
            let node = self.nodes.get(id).ok_or(Error::NodeNotFound(*id))?;
            let position = NodePosition {
                x: node.position().x + dx,
                y: node.position().y + dy,
            };
            position.validate()?;
            moves.push((*id, position));
        }
        comment.position = position;
        for (id, position) in moves {
            self.nodes
                .get_mut(&id)
                .expect("validated node")
                .set_position(position)?;
        }
        Ok(())
    }

    pub fn remove_comment(&mut self, id: Uuid) {
        self.comments.retain(|comment| comment.id != id);
    }
}
