use serde::{Deserialize, Serialize};

/// A place the geocoder found.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Place {
    /// The latitude, in degrees north of the equator.
    pub latitude: f64,
    /// The longitude, in degrees east of Greenwich.
    pub longitude: f64,
    /// The whole address in a line, as the server formats it.
    pub name: String,
    /// What the place is, in two steps, such as `building` and `house`, or `place` and `city`.
    pub category: Option<String>,
    /// The second step of what the place is. See [`Place::category`].
    pub kind: Option<String>,
    /// The address in its parts.
    pub address: Address,
    /// The rectangle that holds the place: a house's is tiny, a country's is the country.
    pub bounds: Option<Bounds>,
    /// The place's ID in OpenStreetMap, such as `way/123456`.
    pub osm: Option<String>,
    /// Whose data this is. Show it wherever you show the place: the licence requires it.
    pub attribution: String,
}

impl Place {
    /// The distance to another position in kilometers, along the earth's surface.
    pub fn distance_to(&self, latitude: f64, longitude: f64) -> f64 {
        const EARTH_RADIUS_KM: f64 = 6371.0088;

        let (from, to) = (self.latitude.to_radians(), latitude.to_radians());
        let half_chord = ((to - from) / 2.0).sin().powi(2)
            + from.cos()
                * to.cos()
                * ((longitude - self.longitude).to_radians() / 2.0)
                    .sin()
                    .powi(2);

        2.0 * EARTH_RADIUS_KM * half_chord.sqrt().asin()
    }
}

/// The parts of a place's address. Each is `None` when the place has no such part.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Address {
    /// The house number.
    pub house_number: Option<String>,
    /// The street.
    pub street: Option<String>,
    /// The part of the city, such as a suburb or a quarter.
    pub district: Option<String>,
    /// The city, town, or village.
    pub city: Option<String>,
    /// The state, canton, or province.
    pub state: Option<String>,
    /// The postal code.
    pub postcode: Option<String>,
    /// The country's name.
    pub country: Option<String>,
    /// The country's ISO 3166-1 code in lower case, such as `ch`.
    pub country_code: Option<String>,
}

/// A rectangle on the map.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Bounds {
    /// The southern edge's latitude.
    pub south: f64,
    /// The northern edge's latitude.
    pub north: f64,
    /// The western edge's longitude.
    pub west: f64,
    /// The eastern edge's longitude.
    pub east: f64,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_distance_follows_the_earths_surface() {
        let zurich = Place {
            latitude: 47.3769,
            longitude: 8.5417,
            name: "Zürich".to_owned(),
            category: None,
            kind: None,
            address: Address::default(),
            bounds: None,
            osm: None,
            attribution: String::new(),
        };

        let to_geneva = zurich.distance_to(46.2044, 6.1432);
        assert!((223.0..226.0).contains(&to_geneva), "{to_geneva} km");
        assert!(zurich.distance_to(47.3769, 8.5417) < 0.001);
    }
}
