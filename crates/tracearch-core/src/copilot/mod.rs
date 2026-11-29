//! tracearch-core -- Copilot strategy.
//!
//! The copilot is a separate deterministic engine + LLM layer.
//! It never modifies source files directly; instead it proposes
//! human-reviewable fix plans that the editing toolchain applies.

use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FixProposal {
    pub violation_id: String,
    pub category: String,
    pub current: String,
    pub suggested: String,
    pub explanation: String,
    pub confidence: f64,
    pub affected_files: Vec<String>,
}

impl FixProposal {
    pub fn deadline(self) -> String {
        let now = std::time::SystemTime::now();
        let plus = now + Duration::from_secs(86400);
        plus
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0)
            .to_string()
    }
}

pub struct Copilot;

impl Copilot {
    pub fn propose_fix(_proposal: &FixProposal) -> Result<(), CopilotError> {
        // No-op implementation -- the real LLM call happens in the
        // application wrapper. This keeps the library testable.
        Ok(())
    }
}

#[derive(thiserror::Error, Debug)]
pub enum CopilotError {
    #[error("no model available")]
    NoModel,
    #[error("http: {0}")]
    Http(String),
    #[error("parse: {0}")]
    Parse(String),
}
