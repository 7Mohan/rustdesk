use base::config::keys;
use hbb_common::config;

const APP_NAME: &str = "Our corner";

/// Server address and public key are passed in at build time (GitHub secrets),
/// so they never appear in the public source.
pub fn apply() {
    *config::APP_NAME.write().unwrap() = APP_NAME.to_owned();

    let (Some(host), Some(key)) = (option_env!("OC_SERVER"), option_env!("OC_KEY")) else {
        return;
    };
    let (host, key) = (host.trim(), key.trim());
    if host.is_empty() || key.is_empty() {
        return;
    }

    let mut overwrite = config::OVERWRITE_SETTINGS.write().unwrap();
    overwrite.insert(keys::OPTION_CUSTOM_RENDEZVOUS_SERVER.to_owned(), host.to_owned());
    overwrite.insert("relay-server".to_owned(), host.to_owned());
    overwrite.insert(keys::OPTION_KEY.to_owned(), key.to_owned());
    // An https api-server makes the WebSocket transport use wss://, which Cloudflare Tunnel needs.
    overwrite.insert(keys::OPTION_API_SERVER.to_owned(), format!("https://{host}"));
    overwrite.insert("allow-websocket".to_owned(), "Y".to_owned());
    // Official updates would replace this build with stock RustDesk and drop the settings above.
    overwrite.insert(keys::OPTION_ENABLE_CHECK_UPDATE.to_owned(), "N".to_owned());
    overwrite.insert(keys::OPTION_ALLOW_AUTO_UPDATE.to_owned(), "N".to_owned());
}
