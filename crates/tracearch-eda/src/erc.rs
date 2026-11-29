//! Electrical Rule Check (ERC) engine.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NodeType {
    Input,
    Output,
    Bidirectional,
    Power,
    Ground,
    Analog,
    Passive,
    Unknown,
}

#[derive(Debug, Clone)]
pub struct Pin {
    pub refdes: String,
    pub name: String,
    pub node: String,
    pub node_type: NodeType,
}

#[derive(Debug, Clone)]
pub struct Component {
    pub refdes: String,
    pub value: String,
    pub pins: Vec<Pin>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Violation {
    pub rule: String,
    pub severity: String,
    pub message: String,
    pub component1: String,
    pub component2: Option<String>,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct ErcReport {
    pub passed: bool,
    pub checks: Vec<Violation>,
}

impl ErcReport {
    pub fn add(&mut self, rule: &str, severity: &str, message: &str, c1: &str, c2: Option<&str>, detail: &str) {
        self.checks.push(Violation {
            rule: rule.to_string(),
            severity: severity.to_string(),
            message: message.to_string(),
            component1: c1.to_string(),
            component2: c2.map(String::from),
            detail: detail.to_string(),
        });
        self.passed = self.passed && !matches!(severity, "error");
    }

    pub fn has_errors(&self) -> bool {
        self.checks.iter().any(|v| v.severity == "error")
    }
}

pub fn check_components(components: &[Component]) -> ErcReport {
    let mut report = ErcReport::default();
    let mut node_types: Vec<(String, NodeType)> = Vec::new();

    for c in components {
        for p in &c.pins {
            node_types.push((p.node.clone(), p.node_type));
        }
    }

    for (node, t) in &node_types {
        let node_components: Vec<&Component> = components
            .iter()
            .filter(|c| c.pins.iter().any(|p| p.node == *node))
            .collect();

        for c in &node_components {
            if t == &NodeType::Output && node_components.len() > 1 {
                report.add(
                    "output_drives_output",
                    "error",
                    "Output pin drives another output",
                    &c.refdes,
                    node_components
                        .iter()
                        .filter(|other| other.refdes != c.refdes)
                        .map(|other| other.refdes.as_str())
                        .next(),
                    "An output pin is connected to another output pin on the same node",
                );
            }
        }
    }

    report
}
