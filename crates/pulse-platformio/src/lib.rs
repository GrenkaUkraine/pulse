mod download;
mod monitor;
mod paths;
mod ports;
mod process;
mod runtime;
mod task;
mod workspace;

pub use monitor::{SerialMessage, SerialMonitor};
pub use ports::{SerialPortInfo, serial_ports};
use pulse_core::graph::Graph;
use std::{
    fs::{self, OpenOptions, TryLockError},
    path::Path,
    thread,
    time::Duration,
};
use task::Task;
pub use task::{CancellationToken, ProgressEvent};
pub use workspace::render_project_files;

#[derive(Clone, Copy)]
enum Operation<'a> {
    Prepare,
    Build,
    Upload(&'a str),
}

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
    run(&task, graph, project_path, cache_root, Operation::Prepare)
}

pub fn build(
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
    run(&task, graph, project_path, cache_root, Operation::Build)
}

pub fn upload(
    graph: &Graph,
    project_path: &Path,
    cache_root: &Path,
    port: &str,
    cancellation: CancellationToken,
    on_progress: impl Fn(ProgressEvent) + Send + Sync + 'static,
) -> Result<(), String> {
    cancellation.check()?;
    ports::validate(port)?;
    let task = Task {
        cancel: cancellation,
        progress: Box::new(on_progress),
    };
    run(
        &task,
        graph,
        project_path,
        cache_root,
        Operation::Upload(port),
    )
}

fn run(
    task: &Task,
    graph: &pulse_core::graph::Graph,
    project_path: &Path,
    root: &Path,
    operation: Operation<'_>,
) -> Result<(), String> {
    let project_path = paths::compatible(project_path)?;
    let root = paths::compatible(root)?;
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
    let workspace = workspace::generate(task, graph, project_path)?;
    let python = runtime::ensure(task, root)?;
    let (stage, message, label) = match operation {
        Operation::Build => ("Build", "Compiling project...", "Building project"),
        Operation::Upload(port) => {
            task.check()?;
            ports::validate(port)?;
            task.log(format!("Upload port: {port}"));
            (
                "Upload",
                "Building and uploading project...",
                "Uploading project",
            )
        }
        Operation::Prepare => (
            "Dependencies",
            "Installing the board platform, framework and tools...",
            "Installing project dependencies",
        ),
    };
    task.stage(stage, message)?;
    let mut command = process::command(&python);
    command.args(["-I", "-u", "-X", "utf8", "-m", "platformio"]);
    match operation {
        Operation::Prepare => {
            command.args(["pkg", "install"]);
        }
        Operation::Build => {
            command.arg("run");
        }
        Operation::Upload(port) => {
            command.args(["run", "--target", "upload", "--upload-port", port]);
        }
    }
    command
        .arg("--project-dir")
        .arg(&workspace)
        .arg("--environment")
        .arg("pulse")
        .env("PLATFORMIO_CORE_DIR", root.join("core"));
    process::require_success(
        process::run(task, &mut command, label, Duration::from_secs(1800))?,
        label,
    )?;
    if !matches!(operation, Operation::Prepare) {
        task.log(format!(
            "Build artifacts: {}",
            workspace.join(".pio/build/pulse").display()
        ));
    }
    task.check()?;
    Ok(())
}
