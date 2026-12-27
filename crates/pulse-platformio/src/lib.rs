mod download;
mod process;
mod runtime;
mod task;
mod workspace;

use pulse_core::graph::Graph;
use std::{
    fs::{self, OpenOptions, TryLockError},
    path::Path,
    thread,
    time::Duration,
};
use task::Task;
pub use task::{CancellationToken, ProgressEvent};

pub fn prepare(
    graph: &Graph,
    project_path: &Path,
    cache_root: &Path,
    cancellation: CancellationToken,
    on_progress: impl Fn(ProgressEvent) + Send + Sync + 'static,
) -> Result<(), String> {
    let task = Task {
        cancel: cancellation,
        progress: Box::new(on_progress),
    };
    run(&task, graph, project_path, cache_root)
}

fn run(
    task: &Task,
    graph: &pulse_core::graph::Graph,
    project_path: &Path,
    root: &Path,
) -> Result<(), String> {
    let workspace = workspace::generate(task, graph, project_path)?;
    fs::create_dir_all(root).map_err(|error| error.to_string())?;
    let lock = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(root.join("preparation.lock"))
        .map_err(|error| error.to_string())?;
    task.stage("Environment", "Waiting for the shared tools environment...")?;
    loop {
        task.check()?;
        match lock.try_lock() {
            Ok(()) => break,
            Err(TryLockError::WouldBlock) => thread::sleep(Duration::from_millis(200)),
            Err(error) => return Err(error.to_string()),
        }
    }
    let python = runtime::ensure(task, root)?;
    task.stage(
        "Dependencies",
        "Installing the board platform, framework and tools...",
    )?;
    let mut command = process::command(&python);
    command
        .args([
            "-I",
            "-u",
            "-X",
            "utf8",
            "-m",
            "platformio",
            "pkg",
            "install",
            "--project-dir",
        ])
        .arg(&workspace)
        .arg("--environment")
        .arg("pulse")
        .env("PLATFORMIO_CORE_DIR", root.join("core"));
    process::require_success(
        process::run(
            task,
            &mut command,
            "Installing project dependencies",
            Duration::from_secs(1800),
        )?,
        "Dependency installation",
    )?;
    task.check()?;
    Ok(())
}
