use super::task::Task;
use pulse_core::graph::Graph;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Path, PathBuf},
};

pub fn render_project_files(graph: &Graph) -> Result<BTreeMap<String, String>, String> {
    let board = graph
        .project()
        .board()
        .ok_or_else(|| "Project board is unavailable".to_owned())?;
    let target = &board.target.platformio;
    let generated = pulse_compiler::generate_project(graph)
        .map_err(|error| format!("Cannot generate C++: {error}"))?;
    let mut config = format!(
        "[platformio]
default_envs = pulse

[env:pulse]
platform = {}
board = {}
framework = {}
",
        target.platform, target.board, target.framework
    );
    let libraries: BTreeSet<_> = target
        .libraries
        .iter()
        .chain(&generated.libraries)
        .collect();
    if !libraries.is_empty() {
        config.push_str(
            "lib_deps =
",
        );
        for library in libraries {
            config.push_str(&format!(
                "    {library}
"
            ));
        }
    }
    let mut files = generated.files;
    for name in files.keys() {
        validate_module_path(name)?;
    }
    files.insert("platformio.ini".to_owned(), config);
    files.insert("src/main.cpp".to_owned(), generated.source);
    Ok(files)
}

pub(crate) fn generate(task: &Task, graph: &Graph, project_path: &Path) -> Result<PathBuf, String> {
    task.stage("Project files", "Generating PlatformIO project files...")?;
    let files = render_project_files(graph)?;
    let root = project_path
        .parent()
        .ok_or_else(|| "Project folder is unavailable".to_owned())?
        .join(".pulse")
        .join("build");
    task.check()?;
    fs::create_dir_all(&root).map_err(|error| error.to_string())?;
    export_project_files(&root, &files)?;
    task.log(format!("Workspace: {}", root.display()));
    Ok(root)
}

fn is_module_output(relative: &str) -> bool {
    matches!(
        relative,
        "include/pulse_functions.h"
            | "src/pulse_functions.cpp"
            | "include/pulse_events.h"
            | "src/pulse_events.cpp"
            | "include/pulse_project.h"
    ) || relative.starts_with("include/pulse/")
        || relative.starts_with("src/pulse_generated/")
}

fn validate_module_path(relative: &str) -> Result<(), String> {
    use std::path::Component;
    if !is_module_output(relative)
        || relative.contains(['\\', '\n', '\r'])
        || Path::new(relative)
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
    {
        return Err("Invalid generated module path".to_owned());
    }
    Ok(())
}

fn managed_module_path(root: &Path, relative: &str) -> Result<PathBuf, String> {
    validate_module_path(relative)?;
    let canonical_root = fs::canonicalize(root).map_err(|error| error.to_string())?;
    let path = root.join(relative);
    let mut parent = path.parent();
    while let Some(directory) = parent {
        if directory.exists() {
            let canonical = fs::canonicalize(directory).map_err(|error| error.to_string())?;
            if !canonical.starts_with(&canonical_root) {
                return Err("Generated module path escapes the build workspace".to_owned());
            }
            break;
        }
        parent = directory.parent();
    }
    if path.exists()
        && !fs::canonicalize(&path)
            .map_err(|error| error.to_string())?
            .starts_with(&canonical_root)
    {
        return Err("Generated module file escapes the build workspace".to_owned());
    }
    Ok(path)
}
fn export_project_files(root: &Path, files: &BTreeMap<String, String>) -> Result<(), String> {
    let manifest = root.join(".pulse-generated-files");
    let old = match fs::read_to_string(&manifest) {
        Ok(data) => data,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error.to_string()),
    };
    let paths = files
        .iter()
        .map(|(name, content)| {
            let path = if is_module_output(name) {
                managed_module_path(root, name)?
            } else {
                root.join(name)
            };
            Ok((name, path, content))
        })
        .collect::<Result<Vec<_>, String>>()?;
    let obsolete = old
        .lines()
        .filter(|name| !files.contains_key(*name))
        .map(|name| managed_module_path(root, name))
        .collect::<Result<Vec<_>, _>>()?;
    for path in obsolete {
        match fs::remove_file(path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.to_string()),
        }
    }
    for (name, path, content) in paths {
        fs::create_dir_all(path.parent().expect("generated file parent"))
            .map_err(|error| format!("Cannot create folder for {name}: {error}"))?;
        fs::write(path, content).map_err(|error| format!("Cannot write {name}: {error}"))?;
    }
    fs::write(
        manifest,
        files
            .keys()
            .filter(|name| is_module_output(name))
            .map(|name| format!("{name}\n"))
            .collect::<String>(),
    )
    .map_err(|error| error.to_string())
}
