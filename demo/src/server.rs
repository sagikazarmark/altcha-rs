//! Dioxus generates a JSON client for these routes. The native server and
//! the Cloudflare Worker both implement them using the same backend.

#[cfg(feature = "server")]
use dioxus::server as dioxus_server;
use dioxus_altcha::RawChallenge;
use dioxus_fullstack::{ServerFnError, post};

use crate::api::Outcome;

#[cfg(feature = "server")]
use std::sync::LazyLock;

#[cfg(feature = "server")]
static KEY: LazyLock<String> = LazyLock::new(|| {
    std::env::var("ALTCHA_DEMO_KEY")
        .ok()
        .filter(|key| !key.is_empty())
        .unwrap_or_else(crate::backend::random_key)
});

#[post("/api/challenge")]
pub async fn get_challenge(cost: u32) -> Result<RawChallenge, ServerFnError> {
    let challenge = crate::backend::verifier(&KEY, cost)
        .challenge()
        .map_err(ServerFnError::new)?;
    Ok(RawChallenge::from_challenge(&challenge))
}

#[post("/api/join")]
pub async fn join(name: String, altcha: String) -> Result<Outcome, ServerFnError> {
    static USED: LazyLock<altcha_server::MemoryStore> = LazyLock::new(Default::default);
    let Ok(outcome) = crate::backend::join(&KEY, &*USED, &name, &altcha).await;
    Ok(outcome)
}
