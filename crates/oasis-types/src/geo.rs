//! GeoJSON geometry types — used for Physical Zones and Device positioning.
//! Subset of RFC 7946 as required by DEMP-SPEC v0.6.0 §Safety Zone/Physical Zone.

use serde::{Deserialize, Serialize};

/// A GeoJSON coordinate: [longitude, latitude] per RFC 7946.
pub type Coordinate = [f64; 2];

/// GeoJSON Geometry — supports Point and Polygon, extensible.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum GeoGeometry {
    Point {
        coordinates: Coordinate,
    },
    Polygon {
        coordinates: Vec<Vec<Coordinate>>,
    },
    MultiPolygon {
        coordinates: Vec<Vec<Vec<Coordinate>>>,
    },
}
