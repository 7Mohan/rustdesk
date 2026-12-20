use base::config::keys;
use hbb_common::config;

const APP_NAME: &str = "Our corner";

/// The two laptops reach each other over Tailscale, so connections go straight to the
/// other laptop's Tailscale IP and no ID server is needed.
pub fn apply() {
    *config::APP_NAME.write().unwrap() = APP_NAME.to_owned();

    let mut overwrite = config::OVERWRITE_SETTINGS.write().unwrap();
    overwrite.insert("direct-server".to_owned(), "Y".to_owned());
    // Keeps the app off RustDesk's public ID servers; direct IP connections don't use one.
    overwrite.insert(
        keys::OPTION_CUSTOM_RENDEZVOUS_SERVER.to_owned(),
        "127.0.0.1".to_owned(),
    );
    // Official updates would replace this build with stock RustDesk and drop the settings above.
    overwrite.insert(keys::OPTION_ENABLE_CHECK_UPDATE.to_owned(), "N".to_owned());
    overwrite.insert(keys::OPTION_ALLOW_AUTO_UPDATE.to_owned(), "N".to_owned());
}
