use anyhow::{Context, Result};
use keyring::Entry;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use tracing::info;

use super::KiteClient;

const KEYRING_SERVICE: &str = "kite-tui";
const KEYRING_USER: &str = "access_token";
const KITE_LOGIN_URL: &str = "https://kite.zerodha.com/connect/login?v=3&api_key=";

/// Kite session data returned after successful authentication
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub access_token: String,
    pub public_token: String,
    pub refresh_token: Option<String>,
    pub user_id: String,
    pub user_name: String,
    pub user_shortname: String,
    pub email: String,
    pub user_type: String,
    pub broker: String,
    pub login_time: String,
}

/// Compute the checksum for session generation
/// checksum = SHA256(api_key + request_token + api_secret)
pub fn compute_checksum(api_key: &str, request_token: &str, api_secret: &str) -> String {
    let input = format!("{}{}{}", api_key, request_token, api_secret);
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

/// Return the Kite Connect login URL for the user to open in a browser
pub fn get_login_url(api_key: &str) -> String {
    format!("{}{}", KITE_LOGIN_URL, api_key)
}

/// Interactively guide the user through authentication in the terminal.
/// Returns the access_token on success.
pub async fn run_auth_flow(client: &mut KiteClient, api_secret: &str) -> Result<String> {
    let login_url = get_login_url(&client.api_key);

    println!("\n╔═══════════════════════════════════════════════════════╗");
    println!("║          kite-tui — Authentication Required           ║");
    println!("╚═══════════════════════════════════════════════════════╝\n");
    println!("1. Open this URL in your browser:");
    println!("\n   {}\n", login_url);
    println!("2. Log in with your Zerodha credentials.");
    println!("3. After login, you'll be redirected to a URL like:");
    println!("   https://your-redirect/?request_token=XXXXXX&action=login&status=success");
    println!("\n4. Copy the `request_token` value from that URL.\n");
    print!("Paste your request_token here: ");

    use std::io::{self, BufRead, Write};
    io::stdout().flush().ok();

    let stdin = io::stdin();
    let request_token = stdin
        .lock()
        .lines()
        .next()
        .context("Failed to read from stdin")?
        .context("EOF reading request token")?
        .trim()
        .to_string();

    if request_token.is_empty() {
        anyhow::bail!("No request token provided");
    }

    info!("Generating Kite session with request token");
    let checksum = compute_checksum(&client.api_key, &request_token, api_secret);

    let session: Session = client
        .post_form(
            "/session/token",
            &[
                ("api_key", client.api_key.as_str()),
                ("request_token", request_token.as_str()),
                ("checksum", checksum.as_str()),
            ],
        )
        .await
        .context("Failed to generate Kite session")?;

    info!("Session generated for user: {}", session.user_name);
    println!(
        "\n✅ Authenticated as {} ({})\n",
        session.user_name, session.email
    );

    // Store in OS keychain
    store_access_token(&session.access_token)?;

    Ok(session.access_token)
}

/// Persist the access token in the OS keychain
pub fn store_access_token(token: &str) -> Result<()> {
    let entry = Entry::new(KEYRING_SERVICE, KEYRING_USER).context("Failed to access keychain")?;
    entry.set_password(token).context("Failed to store access token in keychain")?;
    info!("Access token stored in OS keychain");
    Ok(())
}

/// Load a previously stored access token from the OS keychain
pub fn load_access_token() -> Option<String> {
    let entry = Entry::new(KEYRING_SERVICE, KEYRING_USER).ok()?;
    entry.get_password().ok()
}

/// Remove the stored access token (logout)
pub fn clear_access_token() -> Result<()> {
    let entry = Entry::new(KEYRING_SERVICE, KEYRING_USER).context("Failed to access keychain")?;
    entry.delete_credential().context("Failed to clear access token")?;
    info!("Access token cleared from OS keychain");
    Ok(())
}

/// Invalidate the current Kite session (server-side)
pub async fn logout(client: &KiteClient) -> Result<()> {
    // Kite API: DELETE /session/token?api_key=...&access_token=...
    let _: serde_json::Value = client.delete("/session/token").await?;
    clear_access_token()?;
    Ok(())
}
