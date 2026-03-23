//! oasis-sim argument definitions.

use clap::Parser;

#[derive(Parser, Debug)]
#[command(
    name = "oasis-sim",
    version,
    about = "OASIS simulation engine — replays DEMP-SIM scenarios against live SIS instances",
)]
pub struct SimArgs {
    /// Run a DEMP-SIM JSON scenario file.
    #[arg(long, conflicts_with = "scenario")]
    pub file: Option<std::path::PathBuf>,

    /// Run a built-in scenario: zone | system | federated | open
    #[arg(long, conflicts_with = "file")]
    pub scenario: Option<String>,

    /// SIS 1 base URL  [default: http://sis1.oasis.local:8000]
    #[arg(long, default_value = "http://sis1.oasis.local:8000", env = "SIS1_URL")]
    pub sis1: String,

    /// SIS 2 base URL  [default: http://sis2.oasis.local:8080]
    #[arg(long, default_value = "http://sis2.oasis.local:8080", env = "SIS2_URL")]
    pub sis2: String,

    /// SIS 3 base URL  [default: http://sis3.oasis.local:8888]
    #[arg(long, default_value = "http://sis3.oasis.local:8888", env = "SIS3_URL")]
    pub sis3: String,

    /// Admin username used to bootstrap scenarios  [default: root]
    #[arg(long, default_value = "root", env = "OASIS_ADMIN_USERNAME")]
    pub admin_username: String,

    /// Admin password
    #[arg(long, default_value = "changeme", env = "OASIS_ADMIN_PASSWORD")]
    pub admin_password: String,

    /// Default entity password used when creating test users
    #[arg(long, default_value = "changeme", env = "OASIS_DEFAULT_PASSWORD")]
    pub default_password: String,


    /// Speed multiplier for event replay (1.0 = real-time, 0 = instant)
    #[arg(long, default_value = "1.0")]
    pub speed: f64,

    /// Validate the scenario file and exit without executing.
    #[arg(long)]
    pub validate: bool,
}
