# Geocoder for Laravel Rust

[![crates.io](https://img.shields.io/crates/v/geocoder-for-laravel-rust.svg)](https://crates.io/crates/geocoder-for-laravel-rust)
[![docs.rs](https://img.shields.io/docsrs/geocoder-for-laravel-rust)](https://docs.rs/geocoder-for-laravel-rust)
[![tests](https://github.com/swissrust/geocoder-for-laravel-rust/actions/workflows/tests.yml/badge.svg)](https://github.com/swissrust/geocoder-for-laravel-rust/actions/workflows/tests.yml)
[![license](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)

Free geocoding for [Laravel for Rust](https://github.com/laravel/rust-framework) applications, with [Nominatim](https://nominatim.org), the geocoder of OpenStreetMap. No API key, no account, no bill.

Your customers type addresses, and a map wants coordinates. To put a customer on a map, sort your branches by how far they are from a visitor, or show the street a delivery driver's phone reports, you need to turn one into the other:

```rust
if let Some(place) = geocoder::search("Bundesplatz 3, Bern").await? {
    place.latitude;                     // 46.9464883
    place.longitude;                    // 7.4443324
    place.distance_to(47.3769, 8.5417); // 95.78, the kilometers to Zürich's main station

    place.address.postcode;     // Some("3011")
    place.address.country_code; // Some("ch")
}

let place = geocoder::reverse(47.3769, 8.5417).await?; // Some(place): Bahnhofquai, 8001 Zürich
```

The public Nominatim server is free, and asks for three things in return. The package does all three for you:

- **No more than one request each second.** Requests wait in a queue. However many of your requests geocode at once, they are sent one after the other at the rate you configured, and nobody gets an error for being too fast.
- **Cache the results.** Answers are kept for 30 days in your application's cache. A place that was looked up before costs no request and no wait.
- **Say who is asking.** The user agent names your application, from `APP_NAME` and `APP_URL`.

Without the package you write the queue, the cache, and the retries yourself, and find out about the rules when the server blocks you. Or you pay a commercial geocoder for each lookup.

It doesn't fit every job. The public server allows no autocomplete and no bulk imports, and at one request each second a thousand new addresses take seventeen minutes. For those, run a Nominatim server of your own and set `GEOCODER_URL`: see [The public server's rules](#the-public-servers-rules).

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

Check `APP_NAME` and `APP_URL` in your `.env`: they are the user agent, and the public server's policy asks for one that identifies your application. Then try it:

```shell
laravel geocoder:search "Bundesplatz 3, Bern"
laravel geocoder:reverse 47.3769 8.5417
```

Each match is a line with its position and its name, and the attribution follows. This is the first command's output:

```text
46.946488, 7.444332  Bundeshaus – Parlamentsgebäude, 3, Bundesplatz, Gelbes Quartier, Stadtteil I, Bern, Verwaltungskreis Bern-Mittelland, Verwaltungsregion Bern-Mittelland, Bern/Berne, 3011, Schweiz / Suisse / Svizzera / Svizra
Data © OpenStreetMap contributors, ODbL 1.0. http://osm.org/copyright
```

`geocoder:search` shows the best match. `--limit 5` shows up to five. Both commands exit with `1` when nothing was found.

## Usage

### An address to a position

```rust
use geocoder::Place;

let place: Option<Place> = geocoder::search("Bahnhofstrasse 1, Zürich").await?;
```

`search` returns the best match, or `None` when nothing matches. An error means something else: the server couldn't be reached or refused the request.

`Bahnhofstrasse 1, Zürich`, ` bahnhofstrasse 1,  ZÜRICH `, and the same address on the next day are one lookup. A query is put in lower case with single spaces before it is sent and cached.

When a query is ambiguous and a person should choose, ask for several. There are dozens of places named Neustadt:

```rust
let places: Vec<Place> = geocoder::candidates("Neustadt", 5).await?;

for place in places {
    place.name;          // the whole address in a line, to show in the list
    place.address.state; // the state, which tells one Neustadt from the next
}
```

The best match is first. The list is empty when nothing matches.

### A position to an address

```rust
let place: Option<Place> = geocoder::reverse(47.3769, 8.5417).await?;

if let Some(place) = place {
    place.address.street;   // Some("Bahnhofquai")
    place.address.postcode; // Some("8001")
    place.address.city;     // Some("Zürich")
}
```

`reverse` returns `None` where there is no address, such as in the middle of the sea.

### A place

| Field | Example |
| --- | --- |
What the public server answered for `Bundesplatz 3, Bern` in December 2026:

| Field | Value |
| --- | --- |
| `latitude`, `longitude` | `46.9464883`, `7.4443324` |
| `name` | `Bundeshaus – Parlamentsgebäude, 3, Bundesplatz, Gelbes Quartier, Stadtteil I, Bern, Verwaltungskreis Bern-Mittelland, Verwaltungsregion Bern-Mittelland, Bern/Berne, 3011, Schweiz / Suisse / Svizzera / Svizra` |
| `address.house_number`, `street`, `district`, `city`, `state`, `postcode`, `country`, `country_code` | `3`, `Bundesplatz`, `Gelbes Quartier`, `Bern`, `Bern/Berne`, `3011`, `Schweiz / Suisse / Svizzera / Svizra`, `ch` |
| `category`, `kind` | `office`, `government` |
| `bounds` | `south` `46.946176`, `north` `46.9468199`, `west` `7.4436604`, `east` `7.4447715`: the rectangle that holds the place, to fit a map to it. |
| `osm` | `way/254958900`, the place's ID in OpenStreetMap. |
| `attribution` | `Data © OpenStreetMap contributors, ODbL 1.0. http://osm.org/copyright` |

Names are in each place's own languages, which is why a Swiss canton and the country have several. `GEOCODER_LANGUAGE` asks the server for the languages you prefer.

Every part of `address` is an `Option`, because not every place has every part: a village has no district, a lake has no street. `category`, `kind`, `bounds`, and `osm` are `Option`s too.

### The distance between two positions

`place.distance_to(latitude, longitude)` gives the distance to another position in kilometers, in a straight line along the earth's surface. It is a calculation, not a request. To find the branch that is nearest to a visitor's address:

```rust
let Some(visitor) = geocoder::search("Marktgasse 12, Bern").await? else {
    return Ok(None);
};

let nearest = branches.into_iter().min_by(|a, b| {
    visitor
        .distance_to(a.latitude, a.longitude)
        .total_cmp(&visitor.distance_to(b.latitude, b.longitude))
});
```

It is not the distance by road, which is longer: the 96 kilometers from the Bundesplatz to Zürich's main station are a straight line.

### Many addresses

```rust
let places = geocoder::batch(["Bern", "Basel", "Genf"]).await;
```

`batch` returns each address's best match in the order they were given. One address that fails doesn't stop the others: each has its own `Result`, so there is no `?` after `.await`:

```rust
for place in places {
    match place {
        Ok(Some(place)) => { /* found: place.latitude, place.longitude */ }
        Ok(None) => { /* nothing matches this address */ }
        Err(error) => { /* the server couldn't be reached for this one */ }
    }
}
```

Addresses that are cached or repeated cost no request.

The rest wait in the queue, so a thousand new addresses take a thousand seconds against the public server. Run a batch in a queued job, not in a request:

```rust
use laravel::model::update;
use laravel::queue::{Queueable, job};

use crate::models::Customer;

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
                update!(customer {
                    latitude: Some(place.latitude),
                    longitude: Some(place.longitude),
                })
                .await?;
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

When the server answers that it is busy (`429` or a `5xx` status), or the connection fails, the request is tried up to three times, two seconds apart. A `Retry-After` header on a `429` or `503` answer makes the wait as long as the server asks, up to 20 seconds. When it asks for more, the lookup fails at once.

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

| Tool | Arguments | |
| --- | --- | --- |
| `geocoder_search` | `query`, and `limit` (3 when left out, 10 at most) | Finds the coordinates and address of a place, the best matches first |
| `geocoder_reverse` | `latitude`, `longitude` | Finds the address at coordinates |

A caller with a token of its own (`MCP_TOKENS`) needs an ability for these tools: `geocoder.read` for `geocoder_search`, `geocoder_reverse`. The owner of `MCP_TOKEN` and `mcp:serve` at the terminal may call them all. One caller may call each of them 60 times a minute.

`mcp:install` also writes a [skill](skills/geocoder/SKILL.md) that tells coding agents how to use this package.

## Testing your application

The package sends its requests with the framework's HTTP client, so your tests fake them like any other:

```rust
use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn a_customer_is_located_when_they_register(app: Application) {
    let http = client::fake()
        .with(
            "nominatim.openstreetmap.org/search*",
            json!([{
                "lat": "46.9480",
                "lon": "7.4474",
                "display_name": "Bern, Schweiz",
                "address": { "city": "Bern", "postcode": "3011", "country_code": "ch" },
            }]),
        )
        .with("nominatim.openstreetmap.org/reverse*", json!({ "error": "Unable to geocode" }));

    // Call the part of your application that geocodes, and assert on what it stored.

    http.assert_sent_count(1);
}
```

An answer is what Nominatim sends in its `jsonv2` format: a list for a search, one object for a reverse lookup. `lat` and `lon` are text, and only they are required. An empty list, or an object with an `error` for a reverse lookup, is "nothing found".

The queue waits in tests too. Set `GEOCODER_REQUESTS_PER_SECOND` to `1000` in your test environment, or a test that looks up three new addresses takes two seconds.

## License

Geocoder for Laravel Rust is open-source software licensed under the [MIT license](LICENSE.md). The data it returns belongs to the OpenStreetMap contributors and is licensed under the [ODbL](https://opendatacommons.org/licenses/odbl/).
