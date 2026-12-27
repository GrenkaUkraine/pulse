use super::task::Task;
use pulse_core::graph::Graph;
use std::{
    fs,
    path::{Path, PathBuf},
};

pub(crate) fn generate(task: &Task, graph: &Graph, project_path: &Path) -> Result<PathBuf, String> {
    task.stage("Project files", "Generating PlatformIO project files...")?;
    let board = graph
        .project()
        .board()
        .ok_or_else(|| "Project board is unavailable".to_owned())?;
    let target = &board.target.platformio;
    let source =
        pulse_compiler::generate(graph).map_err(|error| format!("Cannot generate C++: {error}"))?;
    let root = project_path
        .parent()
        .ok_or_else(|| "Project folder is unavailable".to_owned())?
        .join(".pulse")
        .join("build");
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
    if !target.libraries.is_empty() {
        config.push_str(
            "lib_deps =
",
        );
        for library in &target.libraries {
            config.push_str(&format!(
                "    {library}
"
            ));
        }
    }
    task.check()?;
    fs::create_dir_all(root.join("src")).map_err(|error| error.to_string())?;
    fs::write(root.join("platformio.ini"), config)
        .map_err(|error| format!("Cannot write platformio.ini: {error}"))?;
    fs::write(root.join("src/main.cpp"), source)
        .map_err(|error| format!("Cannot write main.cpp: {error}"))?;
    task.log(format!("Workspace: {}", root.display()));
    Ok(root)
}
