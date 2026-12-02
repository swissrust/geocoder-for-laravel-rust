//! Free geocoding for [Laravel for Rust](https://github.com/laravel/rust-framework) applications,
//! with [Nominatim](https://nominatim.org), the geocoder of OpenStreetMap.
//!
//! ```no_run
//! # async fn example() -> laravel::Result<()> {
//! if let Some(place) = geocoder::search("Bahnhofstrasse 1, Zürich").await? {
//!     println!("{}, {}", place.latitude, place.longitude);
//! }
//!
//! let place = geocoder::reverse(47.3769, 8.5417).await?;
//! # Ok(())
//! # }
//! ```
//!
//! The public Nominatim server is free, and asks for three things in return: no more than one
//! request each second, results that are cached, and a user agent that says who is asking. The
//! package does all three for you:
//!
//! - **Requests wait in a queue.** However many of your requests geocode at once, they are sent
//!   one after the other at the rate you configured. Nobody gets an error for being too fast.
//! - **Answers are cached**, for 30 days by default, in your application's cache. A place that
//!   was looked up before costs no request and no wait.
//! - **The user agent** names your application, from `APP_NAME` and `APP_URL`.
//!
//! # Getting started
//!
//! Register [`GeocoderServiceProvider`] in `src/app.rs`:
//!
//! ```no_run
//! use laravel::Application;
//!
//! Application::configure().with_providers(|providers| {
//!     providers.add(geocoder::GeocoderServiceProvider);
//! });
//! ```

#![warn(missing_docs)]

mod commands;
mod config;
mod geocoder;
mod nominatim;
mod place;
mod provider;
mod throttle;
mod tools;

pub use config::GeocoderConfig;
pub use place::{Address, Bounds, Place};
pub use provider::GeocoderServiceProvider;

use crate::geocoder::Geocoder;

/// The place that matches an address or a name best, or `None` when nothing matches.
///
/// # Errors
///
/// Fails when the server can't be reached or refuses the request, or when
/// [`GeocoderServiceProvider`] isn't registered.
pub async fn search(query: &str) -> laravel::Result<Option<Place>> {
    Ok(candidates(query, 1).await?.into_iter().next())
}

/// Up to `limit` places that match an address or a name, the best match first. Use it to let a
/// person choose when a query is ambiguous.
///
/// # Errors
///
/// Fails when the server can't be reached or refuses the request, or when
/// [`GeocoderServiceProvider`] isn't registered.
pub async fn candidates(query: &str, limit: usize) -> laravel::Result<Vec<Place>> {
    resolve().await?.search(query, limit).await
}

/// The address at a position, or `None` when there is none, such as in the middle of the sea.
///
/// # Errors
///
/// Fails when the server can't be reached or refuses the request, or when
/// [`GeocoderServiceProvider`] isn't registered.
pub async fn reverse(latitude: f64, longitude: f64) -> laravel::Result<Option<Place>> {
    resolve().await?.reverse(latitude, longitude).await
}

/// Looks up many addresses, and returns each one's best match in the order they were given.
///
/// The addresses are sent one after the other at the configured rate, so a thousand new addresses
/// take a thousand seconds against the public server. Call it from a queued job, not from a
/// request. Addresses that are cached or repeated cost no request.
///
/// One address that fails doesn't stop the others: each has its own result.
pub async fn batch<Q: AsRef<str>>(
    queries: impl IntoIterator<Item = Q>,
) -> Vec<laravel::Result<Option<Place>>> {
    let mut places = Vec::new();

    for query in queries {
        places.push(search(query.as_ref()).await);
    }

    places
}

async fn resolve() -> laravel::Result<laravel::container::Inject<Geocoder>> {
    laravel::container::resolve::<Geocoder>().await
}
