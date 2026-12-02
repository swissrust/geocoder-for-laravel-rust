use std::time::Instant;

use geocoder::{GeocoderServiceProvider, Place};
use laravel::foundation::ApplicationBuilder;
use laravel::http::{Json, client};
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn configure(envs: &[(&'static str, &'static str)]) -> ApplicationBuilder {
    let mut all = vec![
        (
            "APP_KEY",
            "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
        ),
        ("APP_NAME", "Shop"),
        ("APP_URL", "https://shop.example"),
        ("GEOCODER_REQUESTS_PER_SECOND", "1000"),
    ];
    all.extend_from_slice(envs);

    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs(all)
        .with_providers(|providers| {
            providers.add(GeocoderServiceProvider);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/search/{query}", search);
                route.get("/reverse/{latitude}/{longitude}", reverse);
                route.get("/batch", batch);
            });
        })
}

fn create() -> Application {
    configure(&[]).create()
}

fn in_german_and_switzerland() -> Application {
    configure(&[
        ("GEOCODER_LANGUAGE", "de"),
        ("GEOCODER_COUNTRIES", "ch"),
        ("GEOCODER_EMAIL", "maps@shop.example"),
    ])
    .create()
}

fn ten_each_second() -> Application {
    configure(&[("GEOCODER_REQUESTS_PER_SECOND", "10")]).create()
}

async fn search(Params(query): Params<String>) -> laravel::Result<Json<Option<Place>>> {
    Ok(Json(geocoder::search(&query).await?))
}

async fn reverse(
    Params((latitude, longitude)): Params<(f64, f64)>,
) -> laravel::Result<Json<Option<Place>>> {
    Ok(Json(geocoder::reverse(latitude, longitude).await?))
}

async fn batch() -> Json<Vec<Option<String>>> {
    let places = geocoder::batch(["Bern", "Nowhere", "bern ", "Basel"]).await;

    Json(
        places
            .into_iter()
            .map(|place| place.ok().flatten().map(|place| place.name))
            .collect(),
    )
}

/// An answer in Nominatim's `jsonv2` format.
fn found(name: &str, latitude: &str, longitude: &str) -> Value {
    json!({
        "place_id": 1,
        "licence": "Data © OpenStreetMap contributors, ODbL 1.0. http://osm.org/copyright",
        "osm_type": "way",
        "osm_id": 4217,
        "lat": latitude,
        "lon": longitude,
        "category": "building",
        "type": "house",
        "display_name": name,
        "address": {
            "house_number": "1",
            "road": "Bahnhofstrasse",
            "quarter": "City",
            "town": "Zürich",
            "state": "Zürich",
            "postcode": "8001",
            "country": "Schweiz/Suisse/Svizzera/Svizra",
            "country_code": "ch",
        },
        "boundingbox": ["47.3670", "47.3672", "8.5390", "8.5393"],
    })
}

#[laravel::test(app = create)]
async fn an_address_becomes_a_place(app: Application) {
    let http = client::fake().with(
        "nominatim.openstreetmap.org/search*",
        json!([found("Bahnhofstrasse 1, 8001 Zürich", "47.3671", "8.5391")]),
    );

    let place = app
        .get("/search/Bahnhofstrasse%201,%20Z%C3%BCrich")
        .await
        .assert_ok()
        .json();

    assert_eq!(place["latitude"], 47.3671);
    assert_eq!(place["longitude"], 8.5391);
    assert_eq!(place["name"], "Bahnhofstrasse 1, 8001 Zürich");
    assert_eq!(place["address"]["street"], "Bahnhofstrasse");
    assert_eq!(place["address"]["district"], "City");
    assert_eq!(place["address"]["city"], "Zürich");
    assert_eq!(place["address"]["country_code"], "ch");
    assert_eq!(place["bounds"]["north"], 47.3672);
    assert_eq!(place["osm"], "way/4217");
    assert!(
        place["attribution"]
            .as_str()
            .is_some_and(|text| text.contains("OpenStreetMap"))
    );

    http.assert_sent(|request| {
        request.url().contains("q=bahnhofstrasse+1%2C+z%C3%BCrich")
            && request.url().contains("format=jsonv2")
            && request.url().contains("limit=1")
            && request.has_header("user-agent", "Shop (https://shop.example)")
    });
}

#[laravel::test(app = create)]
async fn an_answer_is_cached_and_asked_for_once(app: Application) {
    let http = client::fake().with(
        "nominatim.openstreetmap.org/search*",
        json!([found("Bern", "46.9480", "7.4474")]),
    );

    app.get("/search/Bern").await.assert_ok();
    app.get("/search/Bern").await.assert_ok();
    app.get("/search/%20%20BERN%20").await.assert_ok();

    http.assert_sent_count(1);
}

#[laravel::test(app = create)]
async fn nothing_found_is_none_and_cached_too(app: Application) {
    let http = client::fake().with("nominatim.openstreetmap.org/search*", json!([]));

    assert!(
        app.get("/search/Nowhere")
            .await
            .assert_ok()
            .json()
            .is_null()
    );
    assert!(
        app.get("/search/Nowhere")
            .await
            .assert_ok()
            .json()
            .is_null()
    );

    http.assert_sent_count(1);
}

#[laravel::test(app = create)]
async fn a_position_becomes_an_address(app: Application) {
    let http = client::fake()
        .with(
            "nominatim.openstreetmap.org/reverse?lat=47.376900*",
            found("Hauptbahnhof, Zürich", "47.3769", "8.5417"),
        )
        .with(
            "nominatim.openstreetmap.org/reverse*",
            json!({ "error": "Unable to geocode" }),
        );

    let place = app.get("/reverse/47.3769/8.5417").await.assert_ok().json();
    assert_eq!(place["name"], "Hauptbahnhof, Zürich");
    assert_eq!(place["address"]["postcode"], "8001");

    assert!(
        app.get("/reverse/0/-30.5")
            .await
            .assert_ok()
            .json()
            .is_null()
    );

    http.assert_sent(|request| request.url().contains("lat=0.000000&lon=-30.500000"));
}

#[laravel::test(app = in_german_and_switzerland)]
async fn language_countries_and_email_are_sent_when_configured(app: Application) {
    let http = client::fake().with("nominatim.openstreetmap.org/*", json!([]));

    app.get("/search/Genf").await.assert_ok();

    http.assert_sent(|request| {
        request.url().contains("accept-language=de")
            && request.url().contains("countrycodes=ch")
            && request.url().contains("email=maps%40shop.example")
    });
}

#[laravel::test(app = create)]
async fn a_batch_keeps_its_order_and_asks_for_each_address_once(app: Application) {
    let http = client::fake()
        .with(
            "nominatim.openstreetmap.org/search?q=bern*",
            json!([found("Bern", "46.9480", "7.4474")]),
        )
        .with(
            "nominatim.openstreetmap.org/search?q=basel*",
            json!([found("Basel", "47.5596", "7.5886")]),
        )
        .with("nominatim.openstreetmap.org/search*", json!([]));

    let names = app.get("/batch").await.assert_ok().json();

    assert_eq!(names, json!(["Bern", null, "Bern", "Basel"]));
    http.assert_sent_count(3);
}

#[laravel::test(app = ten_each_second)]
async fn requests_wait_in_a_queue_to_keep_the_rate(app: Application) {
    let _http = client::fake().with("nominatim.openstreetmap.org/*", json!([]));
    let started = Instant::now();

    for city in ["Chur", "Sion", "Zug"] {
        app.get(format!("/search/{city}")).await.assert_ok();
    }

    let waited = started.elapsed().as_millis();
    assert!(
        waited >= 200,
        "three requests at ten each second take 200 ms, and took {waited} ms"
    );
}

#[laravel::test(app = create)]
async fn a_server_that_refuses_is_an_error_and_not_cached(app: Application) {
    let http = client::fake().with("nominatim.openstreetmap.org/*", 403);

    app.get("/search/Bern").await.assert_server_error();
    app.get("/search/Bern").await.assert_server_error();

    http.assert_sent_count(2);
}

#[laravel::test(app = create)]
async fn the_commands_look_places_up(app: Application) {
    let _http = client::fake()
        .with(
            "nominatim.openstreetmap.org/search?q=bern*",
            json!([found("Bern", "46.9480", "7.4474")]),
        )
        .with("nominatim.openstreetmap.org/search*", json!([]))
        .with(
            "nominatim.openstreetmap.org/reverse*",
            found("Hauptbahnhof, Zürich", "47.3769", "8.5417"),
        );

    app.command("geocoder:search Bern")
        .await
        .assert_successful()
        .assert_output_contains("46.948000, 7.447400  Bern")
        .assert_output_contains("OpenStreetMap contributors");
    app.command("geocoder:search Nowhere")
        .await
        .assert_exit_code(1);
    app.command("geocoder:reverse 47.3769 8.5417")
        .await
        .assert_successful()
        .assert_output_contains("Hauptbahnhof, Zürich");
}
