use super::task::Task;
use reqwest::blocking::Client;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};
use uuid::Uuid;

pub(crate) fn client() -> Result<Client, String> {
    let transport = reqwest::Client::builder()
        .user_agent("Pulse-IDE/0.1")
        .connect_timeout(Duration::from_secs(15))
        .read_timeout(Duration::from_secs(15))
        .https_only(true);
    reqwest::blocking::ClientBuilder::from(transport)
        .timeout(Duration::from_secs(600))
        .build()
        .map_err(|error| error.to_string())
}

fn checksum(task: &Task, path: &Path) -> Result<String, String> {
    let mut file = File::open(path).map_err(|error| error.to_string())?;
    let mut hash = Sha256::new();
    let mut buffer = [0; 65536];
    loop {
        task.check()?;
        let size = file.read(&mut buffer).map_err(|error| error.to_string())?;
        if size == 0 {
            break;
        }
        hash.update(&buffer[..size]);
    }
    Ok(format!("{:x}", hash.finalize()))
}

pub(crate) fn fetch(
    task: &Task,
    client: &Client,
    url: &str,
    destination: &Path,
    expected: &str,
) -> Result<(), String> {
    task.check()?;
    if destination.is_file() && checksum(task, destination)?.eq_ignore_ascii_case(expected) {
        task.log("Using a verified cached download.");
        return Ok(());
    }
    let directory = destination
        .parent()
        .ok_or_else(|| "Download folder is unavailable".to_owned())?;
    fs::create_dir_all(directory).map_err(|error| error.to_string())?;
    let partial = directory.join(format!("{}.part", Uuid::new_v4()));
    let result = (|| {
        let mut response = client
            .get(url)
            .send()
            .and_then(|response| response.error_for_status())
            .map_err(|error| format!("Download failed: {error}"))?;
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&partial)
            .map_err(|error| error.to_string())?;
        let mut buffer = [0; 65536];
        let mut downloaded = 0_u64;
        let mut next_log = 4 * 1024 * 1024;
        loop {
            task.check()?;
            let size = response
                .read(&mut buffer)
                .map_err(|error| format!("Download interrupted: {error}"))?;
            if size == 0 {
                break;
            }
            output
                .write_all(&buffer[..size])
                .map_err(|error| error.to_string())?;
            downloaded += size as u64;
            if downloaded >= next_log {
                task.log(format!("Downloaded {} MiB", downloaded / 1024 / 1024));
                next_log += 4 * 1024 * 1024;
            }
        }
        output.sync_all().map_err(|error| error.to_string())?;
        drop(output);
        if !checksum(task, &partial)?.eq_ignore_ascii_case(expected) {
            return Err(
                "The downloaded file failed its integrity check. Retry the download.".to_owned(),
            );
        }
        task.check()?;
        fs::rename(&partial, destination).map_err(|error| error.to_string())?;
        task.log(format!("Download verified ({} bytes).", downloaded));
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&partial);
    }
    result
}

pub(crate) struct StagingDirectory {
    pub path: PathBuf,
}

impl StagingDirectory {
    pub fn new(parent: &Path, prefix: &str) -> Result<Self, String> {
        let path = parent.join(format!(".{prefix}-{}", Uuid::new_v4()));
        fs::create_dir(&path).map_err(|error| error.to_string())?;
        Ok(Self { path })
    }
}

impl Drop for StagingDirectory {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

pub(crate) fn unpack(task: &Task, archive: &Path, destination: &Path) -> Result<(), String> {
    let file = File::open(archive).map_err(|error| error.to_string())?;
    let decoder = flate2::read::GzDecoder::new(file);
    let mut archive = tar::Archive::new(decoder);
    for entry in archive.entries().map_err(|error| error.to_string())? {
        task.check()?;
        let mut entry = entry.map_err(|error| error.to_string())?;
        if !entry
            .unpack_in(destination)
            .map_err(|error| error.to_string())?
        {
            return Err("The Python archive contains an invalid path".to_owned());
        }
    }
    Ok(())
}
