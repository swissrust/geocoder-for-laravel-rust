use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;

use crate::config::GeocoderConfig;
use crate::geocoder::Geocoder;

/// Registers the geocoder and its commands.
///
/// ```no_run
/// use laravel::Application;
///
/// Application::configure().with_providers(|providers| {
///     providers.add(geocoder::GeocoderServiceProvider);
/// });
/// ```
pub struct GeocoderServiceProvider;

impl ServiceProvider for GeocoderServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.discover(env!("CARGO_CRATE_NAME"));
        crate::tools::register();
        mcp::skill("geocoder", include_str!("../skills/geocoder/SKILL.md"));

        let config = app.config().section::<GeocoderConfig>().clone();
        let application = format!("{} ({})", app.config().app.name, app.config().app.url);

        app.instance(Geocoder::new(config, &application));
    }
}
