use laravel::console::{Console, command};

use crate::place::Place;

/// Look up an address or a name.
#[command("geocoder:search")]
pub async fn search(
    /// The address or name, such as "Bahnhofstrasse 1, Zürich".
    query: String,
    /// How many matches to show.
    #[arg(long, default_value_t = 1)]
    limit: usize,
    console: &mut Console,
) -> laravel::Result<u8> {
    let places = crate::candidates(&query, limit).await?;

    Ok(print(&places, console))
}

/// Look up the address at a position.
#[command("geocoder:reverse")]
pub async fn reverse(
    /// The latitude, such as 47.3769.
    #[arg(allow_negative_numbers = true)]
    latitude: f64,
    /// The longitude, such as 8.5417.
    #[arg(allow_negative_numbers = true)]
    longitude: f64,
    console: &mut Console,
) -> laravel::Result<u8> {
    let place = crate::reverse(latitude, longitude).await?;

    Ok(print(place.as_slice(), console))
}

fn print(places: &[Place], console: &mut Console) -> u8 {
    if places.is_empty() {
        console.warn("Nothing was found.");
        return 1;
    }

    for place in places {
        console.line(format!(
            "{:.6}, {:.6}  {}",
            place.latitude, place.longitude, place.name
        ));
    }
    console.line(&places[0].attribution);

    0
}
