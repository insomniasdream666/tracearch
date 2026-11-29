//! tracearch-eda - EDA engine library entry point.

pub mod board;
pub mod drc;
pub mod erc;
pub mod kicad;
pub mod netlist;

pub use board::{Layer, Rectangle, Via, Winding};
pub use drc::DrcReport;
pub use erc::{ErcReport, Component, Pin};
pub use kicad::{KiCadNetlist, load_netlist_from_str, netlist_to_str};
pub use netlist::{Net, NetEntry, NetType};
