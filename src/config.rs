use laravel::config::Section;

/// The geocoder's configuration, read from the `GEOCODER_*` environment variables.
#[derive(Debug, Clone, Section)]
pub struct GeocoderConfig {
    /// The Nominatim server. The default is the public one of OpenStreetMap; set your own
    /// server's address to geocode without its limits.
    #[env("GEOCODER_URL", default = "https://nominatim.openstreetmap.org".to_owned())]
    pub url: String,
    /// How many requests are sent each second at most. The public server allows one.
    #[env("GEOCODER_REQUESTS_PER_SECOND", default = 1.0)]
    pub requests_per_second: f64,
    /// How many days an answer is cached. `0` turns the cache off, which the public server's
    /// usage policy doesn't allow.
    #[env("GEOCODER_CACHE_DAYS", default = 30)]
    pub cache_days: u64,
    /// The cache store that holds the answers. The default is the application's default store.
    #[env("GEOCODER_CACHE_STORE")]
    pub cache_store: Option<String>,
    /// The user agent that says who is asking. The default names the application, from
    /// `APP_NAME` and `APP_URL`.
    #[env("GEOCODER_USER_AGENT")]
    pub user_agent: Option<String>,
    /// An email address the server's operators may reach you at, sent with each request. The
    /// public server asks for one when you send many requests.
    #[env("GEOCODER_EMAIL")]
    pub email: Option<String>,
    /// The languages answers are written in, most wanted first, such as `de,en`. The default is
    /// each place's local language.
    #[env("GEOCODER_LANGUAGE")]
    pub language: Option<String>,
    /// Limits searches to countries, by their ISO 3166-1 codes, such as `ch,de,at`.
    #[env("GEOCODER_COUNTRIES")]
    pub countries: Option<String>,
}
