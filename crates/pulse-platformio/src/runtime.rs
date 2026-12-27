use super::{download, process, task::Task};
use serde::Deserialize;
use std::{
    env, fs,
    path::{Path, PathBuf},
    time::Duration,
};

const INSTALLER_URL: &str = "https://raw.githubusercontent.com/platformio/platformio-core-installer/7d1203d1a6d075a2cb560295888e23bc43c12abb/get-platformio.py";
const INSTALLER_SHA256: &str = "068d5dca983b22ed36a00dea7d42e58b646f0ac495885892f5746357f39a0470";
const PYTHON_CHECK: &str = "import sys, venv, ensurepip, ssl; assert sys.version_info >= (3, 9), 'Python 3.9 or newer required'; assert 'conda' not in sys.version.lower(), 'Conda is not supported'; assert not any(part in sys.executable.lower() for part in ('msys', 'mingw', 'emacs')), 'Unsupported Python distribution'; print(sys.version.split()[0])";

pub(crate) fn python_path(directory: &Path) -> PathBuf {
    if cfg!(windows) {
        directory.join("python.exe")
    } else {
        directory.join("bin/python3")
    }
}

pub(crate) fn core_python(root: &Path) -> PathBuf {
    let environment = root.join("core/penv");
    if cfg!(windows) {
        environment.join("Scripts/python.exe")
    } else {
        environment.join("bin/python")
    }
}

fn compatible(task: &Task, python: &Path) -> Result<bool, String> {
    let mut command = process::command(python);
    command.args(["-I", "-u", "-X", "utf8", "-c", PYTHON_CHECK]);
    match process::run(
        task,
        &mut command,
        "Checking Python",
        Duration::from_secs(20),
    ) {
        Ok(status) => Ok(status.success()),
        Err(error) => {
            task.check()?;
            task.log(error);
            Ok(false)
        }
    }
}

#[derive(Deserialize)]
struct PythonPackage {
    versions: Vec<PythonVersion>,
}
#[derive(Deserialize)]
struct PythonVersion {
    files: Vec<PythonArchive>,
}
#[derive(Deserialize)]
struct PythonArchive {
    name: String,
    system: Vec<String>,
    download_url: String,
    checksum: PythonChecksum,
}
#[derive(Deserialize)]
struct PythonChecksum {
    sha256: String,
}

fn system_type() -> String {
    let os = if cfg!(windows) {
        "windows"
    } else if cfg!(target_os = "macos") {
        "darwin"
    } else {
        "linux"
    };
    let arch = match env::consts::ARCH {
        "x86_64" if cfg!(windows) => "amd64",
        "x86" => "x86",
        "aarch64" => "arm64",
        value => value,
    };
    format!("{os}_{arch}")
}

fn portable(task: &Task, root: &Path) -> Result<PathBuf, String> {
    task.stage("Python", "Downloading portable Python...")?;
    let client = download::client()?;
    let package: PythonPackage = client
        .get("https://api.registry.platformio.org/v3/packages/platformio/tool/python-portable")
        .timeout(Duration::from_secs(30))
        .send()
        .and_then(|response| response.error_for_status())
        .map_err(|error| format!("Cannot query Python packages: {error}"))?
        .json()
        .map_err(|error| error.to_string())?;
    task.check()?;
    let system = system_type();
    let archive = package.versions.into_iter().flat_map(|version| version.files)
        .find(|archive| archive.system.contains(&system))
        .ok_or_else(|| format!("Portable Python is unavailable for {system}. Install Python 3.9 or newer with venv and retry."))?;
    let filename = Path::new(&archive.name)
        .file_name()
        .ok_or_else(|| "Invalid Python package name".to_owned())?;
    let archive_path = root.join("downloads").join(filename);
    download::fetch(
        task,
        &client,
        &archive.download_url,
        &archive_path,
        &archive.checksum.sha256,
    )?;
    task.stage("Python", "Extracting portable Python...")?;
    let staging = download::StagingDirectory::new(root, "python")?;
    download::unpack(task, &archive_path, &staging.path)?;
    let interpreter = python_path(&staging.path);
    if !compatible(task, &interpreter)? {
        return Err("The downloaded Python is not compatible".to_owned());
    }
    let destination = root.join("python");
    if destination.exists() {
        let old = download::StagingDirectory::new(root, "old-python")?;
        let backup = old.path.join("runtime");
        fs::rename(&destination, &backup).map_err(|error| error.to_string())?;
        if let Err(error) = fs::rename(&staging.path, &destination) {
            let _ = fs::rename(&backup, &destination);
            return Err(error.to_string());
        }
    } else {
        fs::rename(&staging.path, &destination).map_err(|error| error.to_string())?;
    }
    Ok(python_path(&destination))
}

fn find_python(task: &Task, root: &Path) -> Result<PathBuf, String> {
    let managed = python_path(&root.join("python"));
    if managed.is_file() && compatible(task, &managed)? {
        return Ok(managed);
    }
    let names: &[&str] = if cfg!(windows) {
        &["python.exe", "python3.exe"]
    } else {
        &["python3", "python"]
    };
    for directory in env::split_paths(&env::var_os("PATH").unwrap_or_default()) {
        if cfg!(windows)
            && directory
                .to_string_lossy()
                .to_lowercase()
                .contains("windowsapps")
        {
            continue;
        }
        for name in names {
            let path = directory.join(name);
            if path.is_file() && compatible(task, &path)? {
                return Ok(path);
            }
        }
    }
    portable(task, root)
}

pub(crate) fn ensure(task: &Task, root: &Path) -> Result<PathBuf, String> {
    task.stage(
        "PlatformIO",
        "Checking the managed PlatformIO environment...",
    )?;
    let core = core_python(root);
    if core.is_file() {
        let mut command = process::command(&core);
        command
            .args(["-I", "-u", "-X", "utf8", "-m", "platformio", "--version"])
            .env("PLATFORMIO_CORE_DIR", root.join("core"));
        match process::run(
            task,
            &mut command,
            "Checking PlatformIO Core",
            Duration::from_secs(30),
        ) {
            Ok(status) if status.success() => return Ok(core),
            Ok(_) => task.log("The managed PlatformIO environment needs repair."),
            Err(error) => {
                task.check()?;
                task.log(error);
            }
        }
    }
    task.stage("Python", "Looking for a compatible Python interpreter...")?;
    let python = find_python(task, root)?;
    task.stage(
        "PlatformIO",
        "Installing PlatformIO in the Pulse IDE environment...",
    )?;
    let installer = root.join("downloads/get-platformio.py");
    download::fetch(
        task,
        &download::client()?,
        INSTALLER_URL,
        &installer,
        INSTALLER_SHA256,
    )?;
    let mut command = process::command(&python);
    command
        .args(["-I", "-u", "-X", "utf8"])
        .arg(&installer)
        .arg("--no-shutdown-piohome")
        .env("PLATFORMIO_CORE_DIR", root.join("core"))
        .env("PIP_CACHE_DIR", root.join("pip-cache"));
    process::require_success(
        process::run(
            task,
            &mut command,
            "Installing PlatformIO Core",
            Duration::from_secs(1800),
        )?,
        "PlatformIO installation",
    )?;
    if !core.is_file() {
        return Err("PlatformIO did not create its Python environment".to_owned());
    }
    let mut command = process::command(&core);
    command
        .args(["-I", "-u", "-X", "utf8", "-m", "platformio", "--version"])
        .env("PLATFORMIO_CORE_DIR", root.join("core"));
    process::require_success(
        process::run(
            task,
            &mut command,
            "Verifying PlatformIO Core",
            Duration::from_secs(30),
        )?,
        "PlatformIO verification",
    )?;
    Ok(core)
}
