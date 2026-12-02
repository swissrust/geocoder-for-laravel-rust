//! What Nominatim answers, and how it becomes a [`Place`].

use serde::Deserialize;
use serde_json::Value;

use crate::place::{Address, Bounds, Place};

const ATTRIBUTION: &str = "Data © OpenStreetMap contributors, ODbL 1.0. https://osm.org/copyright";

#[derive(Deserialize)]
struct Found {
    lat: String,
    lon: String,
    #[serde(default)]
    display_name: String,
    category: Option<String>,
    #[serde(rename = "type")]
    kind: Option<String>,
    #[serde(default)]
    address: Parts,
    boundingbox: Option<[String; 4]>,
    osm_type: Option<String>,
    osm_id: Option<u64>,
    licence: Option<String>,
}

/// The address as Nominatim names its parts, which differ with the size of the settlement.
#[derive(Default, Deserialize)]
struct Parts {
    house_number: Option<String>,
    road: Option<String>,
    pedestrian: Option<String>,
    suburb: Option<String>,
    quarter: Option<String>,
    neighbourhood: Option<String>,
    city: Option<String>,
    town: Option<String>,
    village: Option<String>,
    hamlet: Option<String>,
    municipality: Option<String>,
    state: Option<String>,
    postcode: Option<String>,
    country: Option<String>,
    country_code: Option<String>,
}

/// The places in the answer to a search, which is a list.
pub(crate) fn places_in(answer: Value) -> laravel::Result<Vec<Place>> {
    let found: Vec<Found> = serde_json::from_value(answer)?;

    Ok(found.into_iter().filter_map(place_of).collect())
}

/// The place in the answer to a reverse lookup, which is one place, or an error when there is
/// no address at the position.
pub(crate) fn place_in(answer: Value) -> laravel::Result<Option<Place>> {
    if answer.get("error").is_some() {
        return Ok(None);
    }

    Ok(place_of(serde_json::from_value(answer)?))
}

fn place_of(found: Found) -> Option<Place> {
    let parts = found.address;
    let bounds = found.boundingbox.and_then(|[south, north, west, east]| {
        Some(Bounds {
            south: south.parse().ok()?,
            north: north.parse().ok()?,
            west: west.parse().ok()?,
            east: east.parse().ok()?,
        })
    });

    Some(Place {
        latitude: found.lat.parse().ok()?,
        longitude: found.lon.parse().ok()?,
        name: found.display_name,
        category: found.category,
        kind: found.kind,
        address: Address {
            house_number: parts.house_number,
            street: parts.road.or(parts.pedestrian),
            district: parts.suburb.or(parts.quarter).or(parts.neighbourhood),
            city: parts
                .city
                .or(parts.town)
                .or(parts.village)
                .or(parts.hamlet)
                .or(parts.municipality),
            state: parts.state,
            postcode: parts.postcode,
            country: parts.country,
            country_code: parts.country_code,
        },
        bounds,
        osm: found
            .osm_type
            .zip(found.osm_id)
            .map(|(kind, id)| format!("{kind}/{id}")),
        attribution: found.licence.unwrap_or_else(|| ATTRIBUTION.to_owned()),
    })
}
