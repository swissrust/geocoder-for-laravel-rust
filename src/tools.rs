//! What AI agents can do with the geocoder, through the application's MCP server.

use mcp::Tool;
use serde_json::json;

pub(crate) fn register() {
    mcp::register(
        Tool::new(
            "geocoder_search",
            "Finds the coordinates and the structured address of a place or postal address, with OpenStreetMap's \
             Nominatim. Answers with the best matches, the best first.",
        )
        .text("query", "The address or place, such as `Bahnhofstrasse 1, Zürich`.")
        .optional_number("limit", "How many matches at most, up to 10. 3 when left out.")
        .requires("geocoder.read")
        .limit(60, std::time::Duration::from_secs(60))
        .handle(|arguments| async move {
            let query = arguments["query"].as_str().unwrap_or_default();
            let limit = arguments["limit"].as_u64().unwrap_or(3).clamp(1, 10) as usize;
            let places = crate::candidates(query, limit).await.map_err(|error| error.to_string())?;

            Ok(json!({ "found": places.len(), "places": places, "attribution": "© OpenStreetMap contributors" }))
        }),
    );

    mcp::register(
        Tool::new("geocoder_reverse", "Finds the address at coordinates, with OpenStreetMap's Nominatim.")
            .number("latitude", "The latitude, in degrees.")
            .number("longitude", "The longitude, in degrees.")
            .requires("geocoder.read")
            .limit(60, std::time::Duration::from_secs(60))
            .handle(|arguments| async move {
                let (Some(latitude), Some(longitude)) = (arguments["latitude"].as_f64(), arguments["longitude"].as_f64())
                else {
                    return Err("`latitude` and `longitude` are numbers.".to_owned());
                };
                let place = crate::reverse(latitude, longitude).await.map_err(|error| error.to_string())?;

                Ok(json!({ "found": place.is_some(), "place": place, "attribution": "© OpenStreetMap contributors" }))
            }),
    );
}
