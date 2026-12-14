use crate::error::{AppError, AppResult};

const EARTH_RADIUS_METERS: f64 = 6_371_000.0;

pub fn validate_coordinates(lat: f64, lon: f64) -> AppResult<()> {
    if !lat.is_finite() || !lon.is_finite() {
        return Err(AppError::bad_request("Koordinat GPS tidak valid"));
    }
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lon) {
        return Err(AppError::bad_request("Koordinat GPS di luar rentang valid"));
    }
    Ok(())
}

/// Haversine distance in meters between two WGS84 coordinates.
pub fn haversine_distance_meters(lat1: f64, lon1: f64, lat2: f64, lon2: f64) -> f64 {
    let d_lat = (lat2 - lat1).to_radians();
    let d_lon = (lon2 - lon1).to_radians();

    let lat1_rad = lat1.to_radians();
    let lat2_rad = lat2.to_radians();

    let a = (d_lat / 2.0).sin().powi(2)
        + lat1_rad.cos() * lat2_rad.cos() * (d_lon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());

    (EARTH_RADIUS_METERS * c * 100.0).round() / 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_haversine_zero_distance() {
        let d = haversine_distance_meters(-6.2088, 106.8456, -6.2088, 106.8456);
        assert_eq!(d, 0.0);
    }

    #[test]
    fn test_haversine_known_distance() {
        // ~111.19 km per 1 degree latitude
        let d = haversine_distance_meters(0.0, 0.0, 1.0, 0.0);
        assert!((d - 111_195.0).abs() < 200.0);
    }

    #[test]
    fn test_validate_coordinates_bounds() {
        assert!(validate_coordinates(-6.2, 106.8).is_ok());
        assert!(validate_coordinates(91.0, 106.8).is_err());
        assert!(validate_coordinates(-6.2, 181.0).is_err());
        assert!(validate_coordinates(f64::NAN, 106.8).is_err());
    }
}
