use crate::error::Error;
use uuid::Uuid;

pub(crate) fn render(
    node_id: Uuid,
    path: &str,
    mut source: &str,
    mut resolve: impl FnMut(&str, &str) -> Result<String, Error>,
) -> Result<String, Error> {
    let invalid = |message: &str| Error::InvalidTemplate {
        node_id,
        path: path.to_owned(),
        message: message.to_owned(),
    };
    let mut result = String::new();
    while let Some(start) = source.find("{{") {
        let prefix = &source[..start];
        if prefix.contains("}}") {
            return Err(invalid("unexpected closing delimiter"));
        }
        result.push_str(prefix);
        source = &source[start + 2..];
        let end = source
            .find("}}")
            .ok_or_else(|| invalid("unclosed parameter"))?;
        let (namespace, port) = source[..end]
            .trim()
            .split_once('.')
            .ok_or_else(|| invalid("parameter must have a namespace and a port ID"))?;
        result.push_str(&resolve(namespace, port)?);
        source = &source[end + 2..];
    }
    if source.contains("}}") {
        return Err(invalid("unexpected closing delimiter"));
    }
    result.push_str(source);
    Ok(result)
}
