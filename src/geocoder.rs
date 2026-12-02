use sha2::{Digest, Sha256};
use std::sync::Arc;
use std::time::Duration;

use laravel::cache;
use laravel::http::client::{self, Error};
use serde_json::Value;

use crate::config::GeocoderConfig;
use crate::nominatim;
use crate::place::Place;
use crate::throttle::Throttle;

const DAY: Duration = Duration::from_secs(24 * 60 * 60);
const PATIENCE: Duration = Duration::from_secs(20);
/// How often a request is tried when the server is busy or says to slow down.
const ATTEMPTS: u32 = 3;

/// The geocoder of this process: its settings, and the queue its requests wait in.
#[derive(Clone)]
pub(crate) struct Geocoder(Arc<Inner>);

struct Inner {
    config: GeocoderConfig,
    user_agent: String,
    throttle: Throttle,
}

impl Geocoder {
    pub(crate) fn new(config: GeocoderConfig, application: &str) -> Self {
        Self(Arc::new(Inner {
            user_agent: config
                .user_agent
                .clone()
                .filter(|user_agent| !user_agent.trim().is_empty())
                .unwrap_or_else(|| application.to_owned()),
            throttle: Throttle::new(config.requests_per_second),
            config,
        }))
    }

    pub(crate) async fn search(&self, query: &str, limit: usize) -> laravel::Result<Vec<Place>> {
        let query = normalized(query);
        if query.is_empty() || limit == 0 {
            return Ok(Vec::new());
        }

        let config = &self.0.config;
        let key = format!(
            "geocoder:search:{}",
            fingerprint_of(&[
                &query,
                &limit.to_string(),
                config.language.as_deref().unwrap_or_default(),
                config.countries.as_deref().unwrap_or_default(),
            ])
        );
        if let Some(places) = self.cached(&key).await? {
            return Ok(places);
        }

        let mut parameters = vec![
            ("q", query),
            ("format", "jsonv2".to_owned()),
            ("addressdetails", "1".to_owned()),
            ("limit", limit.to_string()),
        ];
        if let Some(countries) = &config.countries {
            parameters.push(("countrycodes", countries.clone()));
        }

        let places = nominatim::places_in(self.ask("search", parameters).await?)?;
        self.remember(&key, &places).await?;

        Ok(places)
    }

    pub(crate) async fn reverse(
        &self,
        latitude: f64,
        longitude: f64,
    ) -> laravel::Result<Option<Place>> {
        // Six decimals are a tenth of a meter, and make positions that are the same share a key.
        let (latitude, longitude) = (format!("{latitude:.6}"), format!("{longitude:.6}"));
        let language = self.0.config.language.as_deref().unwrap_or_default();
        let key = format!(
            "geocoder:reverse:{}",
            fingerprint_of(&[&latitude, &longitude, language])
        );
        if let Some(places) = self.cached(&key).await? {
            return Ok(places.into_iter().next());
        }

        let parameters = vec![
            ("lat", latitude),
            ("lon", longitude),
            ("format", "jsonv2".to_owned()),
            ("addressdetails", "1".to_owned()),
        ];
        let place = nominatim::place_in(self.ask("reverse", parameters).await?)?;
        self.remember(&key, place.as_slice()).await?;

        Ok(place)
    }

    /// Sends one request, when it is its turn in the queue.
    async fn ask(
        &self,
        endpoint: &str,
        mut parameters: Vec<(&'static str, String)>,
    ) -> laravel::Result<Value> {
        let config = &self.0.config;
        if let Some(language) = &config.language {
            parameters.push(("accept-language", language.clone()));
        }
        if let Some(email) = &config.email {
            parameters.push(("email", email.clone()));
        }

        self.0.throttle.turn().await;

        let answer = client::get(format!("{}/{endpoint}", config.url.trim_end_matches('/')))
            .query(parameters)
            .header("user-agent", &self.0.user_agent)
            .accept_json()
            .timeout(PATIENCE)
            .retry(ATTEMPTS, Duration::from_secs(2))
            .retry_when(|error, _| is_worth_retrying(error))
            .await?;

        Ok(answer.json()?)
    }

    async fn cached(&self, key: &str) -> laravel::Result<Option<Vec<Place>>> {
        if self.0.config.cache_days == 0 {
            return Ok(None);
        }

        match &self.0.config.cache_store {
            Some(store) => cache::store(store)?.get(key).await,
            None => cache::get(key).await,
        }
    }

    async fn remember(&self, key: &str, places: &[Place]) -> laravel::Result<()> {
        if self.0.config.cache_days == 0 {
            return Ok(());
        }

        // A place that wasn't found may be mapped tomorrow, so that answer is kept for a day only.
        let kept_for = if places.is_empty() {
            DAY
        } else {
            DAY * u32::try_from(self.0.config.cache_days).unwrap_or(u32::MAX)
        };

        match &self.0.config.cache_store {
            Some(store) => cache::store(store)?.put(key, places, kept_for).await,
            None => cache::put(key, places, kept_for).await,
        }
    }
}

/// A busy server and a lost connection pass. A request the server calls wrong stays wrong.
fn is_worth_retrying(error: &Error) -> bool {
    match error {
        Error::Connection(_) => true,
        Error::Status(_) => error
            .response()
            .is_some_and(|response| response.status() == 429 || response.server_error()),
        _ => false,
    }
}

/// The query in lower case with single spaces, so that the same address typed twice is one
/// request.
fn normalized(query: &str) -> String {
    query
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// SHA-256, so nobody who chooses what is searched can aim at the kept answer of another
/// search. Each part is followed by its end, so `ab`, `c` isn't `a`, `bc`.
fn fingerprint_of(parts: &[&str]) -> String {
    let mut hash = Sha256::new();
    for part in parts {
        hash.update(part.as_bytes());
        hash.update([0]);
    }

    hash.finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_address_typed_differently_is_one_query() {
        assert_eq!(
            normalized("  Bahnhofstrasse 1,\n ZÜRICH "),
            "bahnhofstrasse 1, zürich"
        );
    }

    #[test]
    fn fingerprints_tell_parts_apart() {
        assert_ne!(fingerprint_of(&["ab", "c"]), fingerprint_of(&["a", "bc"]));
        assert_eq!(
            fingerprint_of(&["zürich", "1"]),
            fingerprint_of(&["zürich", "1"])
        );
    }
}
