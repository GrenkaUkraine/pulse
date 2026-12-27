use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

#[derive(Clone, Default)]
pub struct CancellationToken(Arc<AtomicBool>);

impl CancellationToken {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }
    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
    pub fn check(&self) -> Result<(), String> {
        if self.is_cancelled() {
            Err("Preparation cancelled".to_owned())
        } else {
            Ok(())
        }
    }
}

pub enum ProgressEvent {
    Stage { stage: String, message: String },
    Log(String),
}

pub(crate) struct Task {
    pub cancel: CancellationToken,
    pub progress: Box<dyn Fn(ProgressEvent) + Send + Sync>,
}

impl Task {
    pub fn check(&self) -> Result<(), String> {
        self.cancel.check()
    }
    pub fn stage(&self, stage: &str, message: &str) -> Result<(), String> {
        self.check()?;
        (self.progress)(ProgressEvent::Stage {
            stage: stage.to_owned(),
            message: message.to_owned(),
        });
        Ok(())
    }
    pub fn log(&self, line: impl AsRef<str>) {
        let line = line.as_ref().trim();
        if !line.is_empty() {
            (self.progress)(ProgressEvent::Log(line.chars().take(2000).collect()));
        }
    }
}
