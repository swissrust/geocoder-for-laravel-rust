# Geocoder for Laravel Rust

[![crates.io](https://img.shields.io/crates/v/geocoder-for-laravel-rust.svg)](https://crates.io/crates/geocoder-for-laravel-rust)
[![docs.rs](https://img.shields.io/docsrs/geocoder-for-laravel-rust)](https://docs.rs/geocoder-for-laravel-rust)
[![tests](https://github.com/swissrust/geocoder-for-laravel-rust/actions/workflows/tests.yml/badge.svg)](https://github.com/swissrust/geocoder-for-laravel-rust/actions/workflows/tests.yml)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)

Free geocoding for [Laravel for Rust](https://github.com/laravel/rust-framework) applications, with [Nominatim](https://nominatim.org), the geocoder of OpenStreetMap. No API key, no account, no bill.

```rust
if let Some(place) = geocoder::search("Bundesplatz 3, Bern").await? {
    place.latitude;             // 46.946488
    place.longitude;            // 7.444332
    place.address.postcode;     // Some("3011")
    place.address.country_code; // Some("ch")
}

let place = geocoder::reverse(47.3769, 8.5417).await?; // Bahnhofquai, 8001 Zürich
```

The public Nominatim server is free, and asks for three things in return. The package does all three for you:

- **No more than one request each second.** Requests wait in a queue. However many of your requests geocode at once, they are sent one after the other at the rate you configured, and nobody gets an error for being too fast.
- **Cache the results.** Answers are kept for 30 days in your application's cache. A place that was looked up before costs no request and no wait.
- **Say who is asking.** The user agent names your application, from `APP_NAME` and `APP_URL`.

## Installation

```shell
cargo add geocoder-for-laravel-rust
```

Register the provider in `src/app.rs`:

```rust
Application::configure().with_providers(|providers| {
    providers.add(geocoder::GeocoderServiceProvider);
});
```

Check `APP_NAME` and `APP_URL` in your `.env`: the public server refuses user agents that don't identify an application. Then try it:

```shell
laravel geocoder:search "Bundesplatz 3, Bern"
laravel geocoder:reverse 47.3769 8.5417
```

## Usage

### An address to a position

```rust
let place: Option<Place> = geocoder::search("Bahnhofstrasse 1, Zürich").await?;
```

`search` returns the best match, or `None` when nothing matches. When a query is ambiguous and a person should choose, ask for several:

```rust
let places: Vec<Place> = geocoder::candidates("Neustadt", 5).await?;
```

### A position to an address

```rust
let place: Option<Place> = geocoder::reverse(latitude, longitude).await?;
```

### A place

| Field | Example |
| --- | --- |
| `latitude`, `longitude` | `46.946488`, `7.444332` |
| `name` | `Bundeshaus, 3, Bundesplatz, Bern, 3011, Schweiz` |
| `address.house_number`, `street`, `district`, `city`, `state`, `postcode`, `country`, `country_code` | `3`, `Bundesplatz`, `Gelbes Quartier`, `Bern`, `Bern`, `3011`, `Schweiz`, `ch` |
| `category`, `kind` | `office`, `government` |
| `bounds` | The rectangle that holds the place, to fit a map to it. |
| `osm` | `way/123456`, the place's ID in OpenStreetMap. |
| `attribution` | `Data © OpenStreetMap contributors, ODbL 1.0.` |

`place.distance_to(latitude, longitude)` gives the distance to another position in kilometers.

### Many addresses

```rust
let places = geocoder::batch(["Bern", "Basel", "Genf"]).await;
```

`batch` returns each address's best match in the order they were given. One address that fails doesn't stop the others: each has its own `Result`. Addresses that are cached or repeated cost no request.

The rest wait in the queue, so a thousand new addresses take a thousand seconds against the public server. Run a batch in a queued job, not in a request:

```rust
use laravel::queue::{Queueable, job};

#[derive(Queueable)]
pub struct LocateCustomers {
    pub customer_ids: Vec<i64>,
}

#[job]
impl LocateCustomers {
    async fn handle(self) -> laravel::Result<()> {
        for id in self.customer_ids {
            let mut customer = Customer::find_or_fail(id).await?;

            if let Some(place) = geocoder::search(&customer.address).await? {
                customer.latitude = Some(place.latitude);
                customer.longitude = Some(place.longitude);
                customer.save().await?;
            }
        }

        Ok(())
    }
}
```

## Configuration

| Variable | Default | What it does |
| --- | --- | --- |
| `GEOCODER_URL` | `https://nominatim.openstreetmap.org` | The Nominatim server. |
| `GEOCODER_REQUESTS_PER_SECOND` | `1` | How many requests are sent each second at most. |
| `GEOCODER_CACHE_DAYS` | `30` | How long an answer is cached. Nothing found is cached for one day. `0` turns the cache off. |
| `GEOCODER_CACHE_STORE` | the default store | The cache store that holds the answers. |
| `GEOCODER_USER_AGENT` | `APP_NAME (APP_URL)` | Who is asking. |
| `GEOCODER_EMAIL` | | An address the server's operators may reach you at. The public server asks for one when you send many requests. |
| `GEOCODER_LANGUAGE` | each place's own | The languages answers are written in, such as `de,en`. |
| `GEOCODER_COUNTRIES` | | Limits searches to countries, such as `ch,de,at`. |

## How the queue works

Every request to the server passes one gate in the process, which lets one through each interval. Requests wait there in the order they arrived. A cached answer never reaches the gate.

When the server answers that it is busy (`429` or a `5xx` status), the request is tried up to three times, waiting as long as the server asks.

**The gate is per process.** A web server and a queue worker are two processes, and each keeps the rate on its own. Against the public server, geocode in one of them: usually the queue worker. With a Nominatim server of your own, raise `GEOCODER_REQUESTS_PER_SECOND` and don't think about it.

## The public server's rules

The [usage policy](https://operations.osmfoundation.org/policies/nominatim/) of `nominatim.openstreetmap.org` is short, and worth reading. Beyond what the package does for you:

- **Show the attribution.** Wherever you show a place, show `place.attribution` too. The data's licence, the ODbL, requires it.
- **No autocomplete.** Don't geocode while a person types.
- **No bulk imports.** The server is run on donations for occasional lookups. To geocode a large database, [install Nominatim yourself](https://nominatim.org/release-docs/latest/admin/Installation/) or use a commercial provider that runs it, and set `GEOCODER_URL`.

## AI agents

With [MCP for Laravel Rust](https://github.com/swissrust/mcp-for-laravel-rust) in your application, Claude Code and other agents can use the package:

```sh
cargo add mcp-for-laravel-rust
laravel mcp:install
```

| Tool | |
| --- | --- |
| `geocoder_search` | Finds the coordinates and address of a place |
| `geocoder_reverse` | Finds the address at coordinates |

A caller with a token of its own (`MCP_TOKENS`) needs an ability for these tools: `geocoder.read` for `geocoder_search`, `geocoder_reverse`. The owner of `MCP_TOKEN` and `mcp:serve` at the terminal may call them all. One caller may call `geocoder_search` and `geocoder_reverse` 60 times a minute.

`mcp:install` also writes a [skill](skills/geocoder/SKILL.md) that tells coding agents how to use this package.

## Testing your application

The package sends its requests with the framework's HTTP client, so your tests fake them like any other:

```rust
let http = client::fake().with(
    "nominatim.openstreetmap.org/search*",
    json!([{ "lat": "46.9480", "lon": "7.4474", "display_name": "Bern" }]),
);
```

## License

Geocoder for Laravel Rust is open-source software licensed under the [MIT license](LICENSE.md). The data it returns belongs to the OpenStreetMap contributors and is licensed under the [ODbL](https://opendatacommons.org/licenses/odbl/).
