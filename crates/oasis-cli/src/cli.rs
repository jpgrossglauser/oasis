//! CLI argument definitions using clap derive.

use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "oasis-cli",
    version,
    about = "OASIS — Open Alert and Safety Information System CLI\nManages DEMP Safety Information Systems (DEMP-SPEC v0.6.0)",
    long_about = None,
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Authenticate against a SIS and store credentials locally.
    Login(LoginArgs),

    /// Invalidate the current session and remove stored credentials.
    Logout,

    /// Show the current session configuration.
    #[command(name = "config")]
    Config(ConfigArgs),

    /// Manage Safety Zones.
    #[command(subcommand)]
    Zone(ZoneCommand),

    /// Manage Entities.
    #[command(subcommand)]
    Entity(EntityCommand),

    /// Manage Devices.
    #[command(subcommand)]
    Device(DeviceCommand),

    /// Send a DEMP Alert into a Safety Zone.
    Alert(AlertArgs),

    /// Print version information.
    Version,

    /// Monitor a SIS — stream live events from all zone rooms to the terminal.
    Monitor(MonitorArgs),
}

// ─── Login / Logout ───────────────────────────────────────────────────────────

#[derive(Args)]
pub struct LoginArgs {
    /// SIS base URL (e.g. http://sis1.oasis.local:8000)
    #[arg(long, env = "OASIS_SIS_URL")]
    pub url: String,

    /// Username (local part only, e.g. `root`)
    #[arg(long, env = "OASIS_USERNAME")]
    pub username: String,

    /// Password
    #[arg(long, env = "OASIS_CLI_PASSWORD")]
    pub password: String,
}

// ─── Config ──────────────────────────────────────────────────────────────────

#[derive(Args)]
pub struct ConfigArgs {
    #[command(subcommand)]
    pub sub: ConfigSubCommand,
}

#[derive(Subcommand)]
pub enum ConfigSubCommand {
    /// Print the current session as JSON.
    Show,
}

// ─── Zone ────────────────────────────────────────────────────────────────────

#[derive(Subcommand)]
pub enum ZoneCommand {
    /// Create a new Safety Zone.
    Create(ZoneCreateArgs),
    /// Delete a Safety Zone.
    Delete(ZoneDeleteArgs),
    /// Zone metadata sub-commands.
    #[command(subcommand)]
    Metadata(ZoneMetadataCommand),
}

#[derive(Args)]
pub struct ZoneCreateArgs {
    /// Zone display name.
    #[arg(long)]
    pub name: String,

    /// Directory visibility: public | private  [default: public]
    #[arg(long, default_value = "public")]
    pub visibility: String,

    /// Join rule: public | invite  [default: invite]
    #[arg(long, default_value = "invite")]
    pub access: String,
}

#[derive(Args)]
pub struct ZoneDeleteArgs {
    /// Room/Zone ID (e.g. !abc:sis1.oasis.local)
    #[arg(long)]
    pub id: String,
}

#[derive(Subcommand)]
pub enum ZoneMetadataCommand {
    /// Set zone metadata (type, geometry, etc.)
    Set(ZoneMetadataSetArgs),
    /// Get zone metadata.
    Get(ZoneMetadataGetArgs),
}

#[derive(Args)]
pub struct ZoneMetadataSetArgs {
    /// Zone ID.
    #[arg(long)]
    pub id: String,

    /// Zone type: physical | virtual
    #[arg(long)]
    pub r#type: String,

    /// Zone mobility (physical only): static | dynamic
    #[arg(long)]
    pub mobility: Option<String>,

    /// Latitude of zone centroid (physical zones).
    #[arg(long)]
    pub latitude: Option<f64>,

    /// Longitude of zone centroid (physical zones).
    #[arg(long)]
    pub longitude: Option<f64>,

    /// Zone width in metres (physical zones).
    #[arg(long)]
    pub width: Option<f64>,

    /// Zone length in metres (physical zones).
    #[arg(long)]
    pub length: Option<f64>,

    /// Directory visibility: public | private
    #[arg(long)]
    pub visibility: Option<String>,

    /// Join rule: public | invite
    #[arg(long)]
    pub access: Option<String>,
}

#[derive(Args)]
pub struct ZoneMetadataGetArgs {
    /// Zone ID.
    #[arg(long)]
    pub id: String,
}

// ─── Entity ──────────────────────────────────────────────────────────────────

#[derive(Subcommand)]
pub enum EntityCommand {
    /// Register a new entity on the currently logged-in SIS.
    Create(EntityCreateArgs),
    /// Add an entity to a Safety Zone.
    Add(EntityAddArgs),
    /// Entity metadata sub-commands.
    #[command(subcommand)]
    Metadata(EntityMetadataCommand),
}

#[derive(Args)]
pub struct EntityCreateArgs {
    /// Username for the new entity.
    #[arg(long)]
    pub username: String,

    /// Password for the new entity.
    #[arg(long, env = "OASIS_DEFAULT_PASSWORD")]
    pub password: String,
}

#[derive(Args)]
pub struct EntityAddArgs {
    /// Full Matrix user ID of the entity (e.g. @alice:sis1.oasis.local).
    #[arg(long)]
    pub id: String,

    /// Zone/Room ID to add the entity to.
    #[arg(long)]
    pub zone: String,

    /// Remote SIS URL if the entity belongs to a different SIS (federated join).
    #[arg(long)]
    pub sis_url: Option<String>,
}

#[derive(Subcommand)]
pub enum EntityMetadataCommand {
    Set(EntityMetadataSetArgs),
    Get(EntityMetadataGetArgs),
}

#[derive(Args)]
pub struct EntityMetadataSetArgs {
    /// Entity ID (e.g. @alice:sis1.oasis.local).
    #[arg(long)]
    pub id: String,

    /// Entity role: individual | organization | agent
    #[arg(long)]
    pub role: String,
}

#[derive(Args)]
pub struct EntityMetadataGetArgs {
    /// Entity ID.
    #[arg(long)]
    pub id: String,
}

// ─── Device ──────────────────────────────────────────────────────────────────

#[derive(Subcommand)]
pub enum DeviceCommand {
    /// Device metadata sub-commands.
    #[command(subcommand)]
    Metadata(DeviceMetadataCommand),
}

#[derive(Subcommand)]
pub enum DeviceMetadataCommand {
    Set(DeviceMetadataSetArgs),
    Get(DeviceMetadataGetArgs),
}

#[derive(Args)]
pub struct DeviceMetadataSetArgs {
    /// Device identifier.
    #[arg(long)]
    pub id: String,

    /// Owning entity ID (e.g. @alice:sis1.oasis.local).
    #[arg(long)]
    pub entity: String,

    /// Device mode: active | passive
    #[arg(long)]
    pub mode: String,
}

#[derive(Args)]
pub struct DeviceMetadataGetArgs {
    /// Device identifier.
    #[arg(long)]
    pub id: String,

    /// Owning entity ID.
    #[arg(long)]
    pub entity: String,
}

// ─── Alert ───────────────────────────────────────────────────────────────────

#[derive(Args)]
pub struct AlertArgs {
    /// Target zone ID (required for zone-scoped alerts).
    #[arg(long)]
    pub zone: Option<String>,

    /// Alert level: test | information | warning | emergency
    #[arg(long, default_value = "test")]
    pub level: String,

    /// Alert propagation: zone | system | federated | open
    #[arg(long, default_value = "zone")]
    pub propagation: String,

    /// Alert name / title.
    #[arg(long)]
    pub name: String,

    /// Optional alert description.
    #[arg(long)]
    pub description: Option<String>,

    /// Federation cluster ID (required for federated alerts).
    #[arg(long)]
    pub cluster: Option<String>,
}

// ─── Monitor ──────────────────────────────────────────────────────────────────

#[derive(Args)]
pub struct MonitorArgs {
    /// SIS base URL to monitor  [default: from active session]
    #[arg(long, env = "OASIS_SIS_URL")]
    pub url: Option<String>,

    /// Username  [default: from active session]
    #[arg(long, env = "OASIS_USERNAME")]
    pub username: Option<String>,

    /// Password (also read from OASIS_CLI_PASSWORD or OASIS_DEFAULT_PASSWORD in .env)
    #[arg(long, env = "OASIS_CLI_PASSWORD")]
    pub password: Option<String>,
}
