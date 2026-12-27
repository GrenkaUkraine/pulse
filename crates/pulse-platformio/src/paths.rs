use std::path::Path;

pub(crate) fn compatible(path: &Path) -> Result<&Path, String> {
    let path = dunce::simplified(path);
    #[cfg(windows)]
    {
        use std::path::{Component, Prefix};
        if let Some(Component::Prefix(prefix)) = path.components().next()
            && matches!(
                prefix.kind(),
                Prefix::Verbatim(_) | Prefix::VerbatimDisk(_) | Prefix::VerbatimUNC(_, _)
            )
        {
            return Err("PlatformIO cannot use this Windows path. Choose a shorter path without reserved file names.".to_owned());
        }
    }
    Ok(path)
}
