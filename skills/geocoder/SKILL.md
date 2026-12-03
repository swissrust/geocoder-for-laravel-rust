---
name: geocoder
description: Turns addresses into coordinates and coordinates into addresses in a Laravel for Rust application, with the geocoder-for-laravel-rust package and OpenStreetMap's Nominatim, free and without an API key. Use when the user asks to geocode an address, find the latitude and longitude of a customer, shop, or event, put addresses on a map, look up the address at a GPS position (reverse geocoding), find the nearest branch or the distance between two places, geocode a list of addresses, or when code calls nominatim.openstreetmap.org directly.
---

# Geocoder

Reach for the `geocoder` crate whenever the application needs coordinates for an address or an address for coordinates. Never call Nominatim with the HTTP client yourself: the public server's policy asks for no more than one request a second, cached results, and a user agent that identifies the application, and the package does all three.

Don't use it for:

- **Autocomplete while a person types.** The public server forbids it. Geocode when the form is submitted.
- **Importing a large table** against the public server. A new address takes a second. Use a Nominatim server of the user's own (`GEOCODER_URL`).
- **Distances by road, routes, or map tiles.** The package has none. `distance_to` is a straight line.

## Core usage

`geocoder::GeocoderServiceProvider` must be registered in `src/app.rs`, or every call returns an error.

```rust
use geocoder::Place;

// The best match, or None when nothing matches. Err: the server couldn't be reached or refused.
let place: Option<Place> = geocoder::search("Bundesplatz 3, 3011 Bern").await?;

// Up to five matches, the best first, to let a person choose.
let places: Vec<Place> = geocoder::candidates("Neustadt", 5).await?;

// The address at a position. None in the middle of the sea.
let place: Option<Place> = geocoder::reverse(47.3769, 8.5417).await?;

// One result per address, in order. No `?`: each address has its own Result.
let places: Vec<laravel::Result<Option<Place>>> = geocoder::batch(["Bern", "Basel"]).await;
```

A `Place`:

| Field | Type | Example |
| --- | --- | --- |
| `latitude`, `longitude` | `f64` | `46.9464883`, `7.4443324` |
| `name` | `String` | the whole address in a line |
| `address.house_number`, `.street`, `.district`, `.city`, `.state`, `.postcode`, `.country`, `.country_code` | `Option<String>` | `3`, `Bundesplatz`, `Gelbes Quartier`, `Bern`, `Bern/Berne`, `3011`, `Schweiz / Suisse / Svizzera / Svizra`, `ch` (lower case) |
| `category`, `kind` | `Option<String>` | `office`, `government` |
| `bounds` | `Option<Bounds>` | `south`, `north`, `west`, `east`, to fit a map |
| `osm` | `Option<String>` | `way/254958900` |
| `attribution` | `String` | must be shown wherever the place is shown |

`place.distance_to(latitude, longitude)` returns kilometers as `f64`. It takes two numbers, not a `Place`.

## Common tasks

**Store coordinates with a record.** Geocode once, when the address is saved or changes, and keep `latitude` and `longitude` in the table. Don't geocode on every page view.

```rust
use laravel::model::update;

// `customer` is a `mut` model with `latitude` and `longitude` columns of `Option<f64>`.
if let Some(place) = geocoder::search(&customer.address).await? {
    update!(customer { latitude: Some(place.latitude), longitude: Some(place.longitude) }).await?;
}
```

**Many addresses.** Do it in a queued job, never in a request: new addresses are sent one a second. README "Many addresses" has the job.

**The nearest of several.** Compare `distance_to` against stored coordinates. It is a calculation and sends no request.

```rust
let nearest = branches.iter().min_by(|a, b| {
    visitor.distance_to(a.latitude, a.longitude).total_cmp(&visitor.distance_to(b.latitude, b.longitude))
});
```

**Nothing found.** Handle `Ok(None)` as "address not found" and tell the person. Don't `unwrap` it, and don't treat it as an error.

## Mistakes to avoid

- `geocoder::batch(..).await?` doesn't compile: `batch` returns a `Vec` of results.
- `distance_to(&other_place)` doesn't compile, and the result is kilometers, not meters.
- The rate limit is per process. Against the public server, geocode in the queue worker only, not in the web server and the worker both.
- Don't add a cache of your own around the calls. Answers are cached for 30 days, "nothing found" for one day, and failures aren't cached. Queries are compared in lower case with single spaces.
- Show `place.attribution` (or "© OpenStreetMap contributors") wherever results are shown. The data's licence requires it.
- `APP_NAME` and `APP_URL` must be real: they are the user agent, and the public server's policy asks for one that identifies the application.

## Configuration

| Variable | Default | |
| --- | --- | --- |
| `GEOCODER_URL` | `https://nominatim.openstreetmap.org` | A Nominatim server of the user's own lifts the limits. |
| `GEOCODER_REQUESTS_PER_SECOND` | `1` | Raise it only with an own server, and in tests. |
| `GEOCODER_CACHE_DAYS` | `30` | `0` turns the cache off, which the public server doesn't allow. |
| `GEOCODER_CACHE_STORE` | the default store | |
| `GEOCODER_USER_AGENT` | `APP_NAME (APP_URL)` | |
| `GEOCODER_EMAIL` | | Sent with each request, so the operators can reach the user. |
| `GEOCODER_LANGUAGE` | each place's own | Such as `de,en`. Without it, Swiss names come as `Bern/Berne` and `Schweiz / Suisse / Svizzera / Svizra`. |
| `GEOCODER_COUNTRIES` | | Limits searches, such as `ch,li`. Not applied to `reverse`. |

## Testing

Requests go through the framework's HTTP client, so fake them. Set `GEOCODER_REQUESTS_PER_SECOND` to `1000` in the test environment, because the queue waits in tests too.

```rust
use laravel::http::client;
use serde_json::json;

let http = client::fake()
    .with(
        "nominatim.openstreetmap.org/search*",
        json!([{ "lat": "46.9480", "lon": "7.4474", "display_name": "Bern", "address": { "city": "Bern", "country_code": "ch" } }]),
    )
    .with("nominatim.openstreetmap.org/reverse*", json!({ "error": "Unable to geocode" }));

// ... call the code that geocodes ...
http.assert_sent_count(1);
```

`lat` and `lon` are text. A search answers with a list (`json!([])` is "nothing found"), a reverse lookup with one object.

## Commands and MCP tools

- `laravel geocoder:search "Bundesplatz 3, Bern"` (`--limit 5` for more matches) and `laravel geocoder:reverse 47.3769 8.5417` print `latitude, longitude  name` lines. Use them to check an address before writing code.
- With `mcp-for-laravel-rust` registered: `geocoder_search` (`query`, optional `limit`, 3 by default, 10 at most) and `geocoder_reverse` (`latitude`, `longitude`). Both need the `geocoder.read` ability, and each allows one caller 60 calls a minute.
