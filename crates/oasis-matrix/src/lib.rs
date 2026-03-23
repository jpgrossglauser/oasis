//! # oasis-matrix
//!
//! Async Matrix/Synapse HTTP client used as the transport layer for OASIS.
//! Exposes the subset of the Matrix Client-Server API (v3) and the Synapse
//! Admin API needed to drive DEMP simulations and CLI operations.

pub mod auth;
pub mod client;
pub mod error;
pub mod events;
pub mod rooms;
pub mod users;

pub use client::MatrixClient;
pub use error::MatrixError;
