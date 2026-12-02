---
name: geocoder
description: Turns addresses into coordinates and back in a Laravel for Rust application, with the geocoder-for-laravel-rust package and OpenStreetMap's Nominatim. Use when geocoding an address, looking up the address of coordinates, geocoding many addresses, or measuring the distance between places.
---

# Geocoder

Use the `geocoder` crate. Never call Nominatim with the HTTP client yourself: the package keeps its usage policy (one request per second, a cache, an identifying user agent).

```rust
let place = geocoder::search("Bahnhofstrasse 1, Zürich").await?;      // Option<Place>
let places = geocoder::candidates("Bahnhofstrasse", 5).await?;        // Vec<Place>, best first
let place = geocoder::reverse(47.3671, 8.5391).await?;                // Option<Place>
let places = geocoder::batch(["Bern", "Basel"]).await?;               // one Option<Place> per query, in order
```

- A `Place` has `latitude`, `longitude`, `name`, `address` (street, house number, postcode, city, state, country, country code), `bounds`, and `distance_to(&other)` in metres.
- `None` means nothing was found. An `Err` means Nominatim couldn't be reached.
- Requests wait in a queue so that at most `GEOCODER_REQUESTS_PER_SECOND` leave, and answers are cached for `GEOCODER_CACHE_DAYS`. Geocode many addresses in a queued job, not in a request.
- Store coordinates with the record once they are known, instead of geocoding on every page view.
- Show "© OpenStreetMap contributors" wherever the results are shown.
- `GEOCODER_LANGUAGE` and `GEOCODER_COUNTRIES` (such as `ch,li`) narrow results. Set `GEOCODER_EMAIL` so the operators can reach you.

## Testing

```rust
let http = client::fake().with("nominatim.openstreetmap.org/search*", json!([{ "lat": "46.9480", "lon": "7.4474", "display_name": "Bern", "address": {} }]));
```

## Agents

With `mcp-for-laravel-rust` registered, agents get `geocoder_search` and `geocoder_reverse`.
