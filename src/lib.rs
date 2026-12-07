//! SigmaOS timer (cron-like scheduler).

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug)]
pub enum TimerError {
    InvalidJob(String),
}
impl fmt::Display for TimerError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidJob(e) => write!(f, "invalid job: {e}"),
        }
    }
}
impl std::error::Error for TimerError {}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TimerJob {
    pub id: String,
    pub name: String,
    pub schedule: String,
    pub command: String,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct TimerConfig {
    pub jobs: BTreeMap<String, TimerJob>,
}

impl Default for TimerConfig {
    fn default() -> Self {
        Self::new()
    }
}

impl TimerConfig {
    pub fn new() -> Self {
        Self {
            jobs: BTreeMap::new(),
        }
    }
    pub fn add_job(&mut self, job: TimerJob) -> Result<(), TimerError> {
        if job.name.is_empty() {
            return Err(TimerError::InvalidJob("name empty".into()));
        }
        self.jobs.insert(job.id.clone(), job);
        Ok(())
    }
    pub fn list_jobs(&self) -> Vec<&TimerJob> {
        self.jobs.values().collect()
    }
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_add_job() {
        let mut cfg = TimerConfig::new();
        cfg.add_job(TimerJob {
            id: "1".to_string(),
            name: "backup".to_string(),
            schedule: "0 0 * * *".to_string(),
            command: "/usr/bin/backup".to_string(),
        })
        .unwrap();
        assert_eq!(cfg.list_jobs().len(), 1);
    }
}
