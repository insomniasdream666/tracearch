//! Design Rule Check (DRC) engine.

use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct DrcViolation {
    pub rule: String,
    pub severity: String,
    pub message: String,
    pub detail: String,
    pub geometry: String,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct DrcReport {
    pub passed: bool,
    pub violations: Vec<DrcViolation>,
}

impl DrcReport {
    pub fn add(&mut self, rule: &str, severity: &str, message: &str, detail: &str, geometry: &str) {
        self.violations.push(DrcViolation {
            rule: rule.to_string(),
            severity: severity.to_string(),
            message: message.to_string(),
            detail: detail.to_string(),
            geometry: geometry.to_string(),
        });
        self.passed = self.passed && !matches!(severity, "error");
    }

    pub fn has_errors(&self) -> bool {
        self.violations.iter().any(|v| v.severity == "error")
    }

    pub fn is_clean(&self) -> bool {
        self.violations.is_empty()
    }
}

pub fn check_design(nets: usize, vias: usize, copper_w: f64, min_clear: f64) -> DrcReport {
    let mut report = DrcReport::default();

    if nets < 1 {
        report.add("net_count", "error", "At least one net is required", "", &format!("nets={}", nets));
    }
    if vias < 0 {
        report.add("negative_vias", "error", "Negative via count", "", &format!("vias={}", vias));
    }
    if copper_w <= 0.0 {
        report.add("min_track_width", "error", "Copper track width must be positive", "", &format!("copper_w={}", copper_w));
    }
    if min_clear < 0.0 {
        report.add("min_clearance", "error", "Minimum clearance must be non-negative", "", &format!("min_clear={}", min_clear));
    }

    report
}

pub fn via_valid(from: super::board::Layer, to: super::board::Layer, _num_layers: u8) -> bool {
    from != to
}
