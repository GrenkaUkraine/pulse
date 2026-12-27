use super::task::Task;
use std::{
    io::{BufRead, BufReader, Read},
    process::{Child, Command, ExitStatus, Stdio},
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

#[cfg(windows)]
struct ProcessGroup {
    _handle: std::os::windows::io::OwnedHandle,
}

#[cfg(windows)]
impl ProcessGroup {
    fn attach(child: &Child) -> Result<Self, String> {
        use std::{
            mem::size_of,
            os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle},
        };
        use windows_sys::Win32::System::JobObjects::{
            AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
            JOBOBJECT_EXTENDED_LIMIT_INFORMATION, JobObjectExtendedLimitInformation,
            SetInformationJobObject,
        };
        let raw = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
        if raw.is_null() {
            return Err(std::io::Error::last_os_error().to_string());
        }
        let handle = unsafe { OwnedHandle::from_raw_handle(raw) };
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        if unsafe {
            SetInformationJobObject(
                handle.as_raw_handle(),
                JobObjectExtendedLimitInformation,
                &limits as *const _ as *const _,
                size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
            )
        } == 0
            || unsafe { AssignProcessToJobObject(handle.as_raw_handle(), child.as_raw_handle()) }
                == 0
        {
            return Err(std::io::Error::last_os_error().to_string());
        }
        Ok(Self { _handle: handle })
    }
}

#[cfg(unix)]
struct ProcessGroup(u32);

#[cfg(unix)]
impl ProcessGroup {
    fn attach(child: &Child) -> Result<Self, String> {
        Ok(Self(child.id()))
    }
}

#[cfg(unix)]
impl Drop for ProcessGroup {
    fn drop(&mut self) {
        unsafe {
            libc::kill(-(self.0 as i32), libc::SIGKILL);
        }
    }
}

fn read_output(
    pipe: impl Read + Send + 'static,
    sender: mpsc::Sender<String>,
) -> thread::JoinHandle<()> {
    thread::spawn(move || {
        for line in BufReader::new(pipe).lines() {
            let Ok(line) = line else { break };
            if sender.send(line).is_err() {
                break;
            }
        }
    })
}

pub(crate) fn command(program: impl AsRef<std::ffi::OsStr>) -> Command {
    let mut command = Command::new(program);
    command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env_remove("PYTHONPATH")
        .env_remove("PYTHONHOME")
        .env_remove("PIP_TARGET")
        .env_remove("PIP_PREFIX")
        .env_remove("PIP_USER")
        .env("PYTHONUNBUFFERED", "1")
        .env("PYTHONNOUSERSITE", "1")
        .env("PIP_DISABLE_PIP_VERSION_CHECK", "1")
        .env("PIP_NO_INPUT", "1")
        .env("PLATFORMIO_SETTING_ENABLE_TELEMETRY", "No")
        .env("PLATFORMIO_SETTING_CHECK_PLATFORMIO_INTERVAL", "0")
        .env("PLATFORMIO_NO_ANSI", "true")
        .env("NO_COLOR", "1")
        .env("TERM", "dumb");
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(0x08000000);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    command
}

pub(crate) fn run(
    task: &Task,
    command: &mut Command,
    label: &str,
    timeout: Duration,
) -> Result<ExitStatus, String> {
    task.check()?;
    task.log(label);
    let mut child = command
        .spawn()
        .map_err(|error| format!("{label}: {error}"))?;
    let group = match ProcessGroup::attach(&child) {
        Ok(group) => group,
        Err(error) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("Cannot manage process: {error}"));
        }
    };
    let (sender, receiver) = mpsc::channel();
    let stdout = child
        .stdout
        .take()
        .map(|pipe| read_output(pipe, sender.clone()));
    let stderr = child
        .stderr
        .take()
        .map(|pipe| read_output(pipe, sender.clone()));
    drop(sender);
    let started = Instant::now();
    let result = loop {
        for line in receiver.try_iter().take(200) {
            task.log(line);
        }
        if let Err(error) = task.check() {
            break Err(error);
        }
        if started.elapsed() > timeout {
            break Err(format!("{label} timed out"));
        }
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) => thread::sleep(Duration::from_millis(100)),
            Err(error) => break Err(format!("Cannot wait for process: {error}")),
        }
    };
    drop(group);
    if result.is_err() {
        let _ = child.kill();
    }
    let _ = child.wait();
    if let Some(reader) = stdout {
        let _ = reader.join();
    }
    if let Some(reader) = stderr {
        let _ = reader.join();
    }
    for line in receiver {
        task.log(line);
    }
    result
}

pub(crate) fn require_success(status: ExitStatus, label: &str) -> Result<(), String> {
    if status.success() {
        Ok(())
    } else {
        Err(format!(
            "{label} failed ({status}). See the log for details."
        ))
    }
}
