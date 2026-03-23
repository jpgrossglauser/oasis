//! Built-in DEMP-SIM scenario definitions.
//!
//! Each scenario is a fully valid SimulationFile that can also be serialised
//! to JSON and used as a reference for custom scenarios.

mod federated;
mod open;
mod system;
mod zone;

pub use federated::federated_alert;
pub use open::open_alert;
pub use system::system_alert;
pub use zone::zone_alert;
