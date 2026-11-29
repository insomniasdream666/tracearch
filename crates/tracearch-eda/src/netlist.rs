//! Netlist representation.

use std::vec::Vec;

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum NetType {
    Signal,
    Power,
    Ground,
    Unconnected,
}

impl Default for NetType {
    fn default() -> Self {
        NetType::Unconnected
    }
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct Net {
    pub id: String,
    pub name: String,
    pub net_type: NetType,
}

#[derive(Debug, Clone, Serialize)]
pub struct NetEntry {
    pub net: String,
    pub node: String,
    pub refdes: String,
    pub xy: (f64, f64),
    pub layer: String,
}

pub fn net_entries(entries: &[(String, String, String, f64, f64, String)]) -> Vec<NetEntry> {
    entries
        .iter()
        .map(|entry| {
            let (net, node, refdes, x, y, layer) = entry;
            NetEntry {
                net: net.clone(),
                node: node.clone(),
                refdes: refdes.clone(),
                xy: (*x, *y),
                layer: layer.clone(),
            }
        })
        .collect()
}
