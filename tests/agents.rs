use geocoder::GeocoderServiceProvider;
use laravel::http::client;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

fn create() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            (
                "APP_KEY",
                "base64:AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=",
            ),
            ("GEOCODER_REQUESTS_PER_SECOND", "100"),
            ("MCP_TOKEN", "agent-agent-agent-agent-agent-agent"),
        ])
        .with_providers(|providers| {
            providers.add(GeocoderServiceProvider);
            providers.add(mcp::McpServiceProvider);
        })
        .create()
}

async fn tool(app: &Application, name: &str, arguments: Value) -> Value {
    let answer: Value = app
        .post("/api/mcp")
        .header("authorization", "Bearer agent-agent-agent-agent-agent-agent")
        .json(json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": name, "arguments": arguments } }))
        .await
        .assert_ok()
        .json();

    answer["result"].clone()
}

#[laravel::test(app = create)]
async fn an_agent_finds_a_place_and_the_address_of_coordinates(app: Application) {
    let place = json!({ "lat": "46.9480", "lon": "7.4474", "display_name": "Bern, Schweiz", "address": { "city": "Bern", "country_code": "ch" } });
    let _http = client::fake()
        .with("nominatim.openstreetmap.org/search*", json!([place]))
        .with("nominatim.openstreetmap.org/reverse*", place.clone());

    let found = tool(&app, "geocoder_search", json!({ "query": "Bern" })).await;
    let reversed = tool(
        &app,
        "geocoder_reverse",
        json!({ "latitude": 46.948, "longitude": 7.4474 }),
    )
    .await;

    assert_eq!(found["isError"], false);
    assert_eq!(found["structuredContent"]["found"], 1);
    assert_eq!(found["structuredContent"]["places"][0]["latitude"], 46.948);
    assert_eq!(reversed["structuredContent"]["found"], true);
}

#[laravel::test(app = create)]
async fn the_skill_is_offered(_app: Application) {
    assert!(
        mcp::skills()
            .iter()
            .any(|(name, contents)| name == "geocoder" && contents.contains("geocoder::search"))
    );
}
