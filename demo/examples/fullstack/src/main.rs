use dioxus::prelude::*;
use dioxus_altcha::{RawChallenge, use_altcha};

#[cfg(feature = "server")]
use {altcha_server::Verifier, std::sync::LazyLock};

#[cfg(feature = "server")]
static VERIFIER: LazyLock<Verifier> = LazyLock::new(|| {
    let key = std::env::var("ALTCHA_KEY").expect("set ALTCHA_KEY on the server");
    Verifier::new(key, 5_000).expect("ALTCHA_KEY must not be empty")
});

fn main() {
    #[cfg(feature = "server")]
    LazyLock::force(&VERIFIER);
    dioxus::launch(Join);
}

#[post("/api/challenge")]
async fn get_challenge() -> Result<RawChallenge, ServerFnError> {
    let challenge = VERIFIER.challenge().map_err(ServerFnError::new)?;
    Ok(RawChallenge::from_challenge(&challenge))
}

#[post("/api/join")]
async fn join(name: String, payload: String) -> Result<String, ServerFnError> {
    // All requests in this process must share the same replay store.
    static USED: LazyLock<altcha_server::MemoryStore> = LazyLock::new(Default::default);

    let name = name.trim();
    if name.is_empty() {
        return Err(ServerFnError::new("Enter a name"));
    }
    VERIFIER
        .forget_expired(&*USED)
        .await
        .map_err(ServerFnError::new)?;
    VERIFIER
        .redeem(&*USED, &payload)
        .await
        .map_err(|_| ServerFnError::new("Verification failed"))?;

    // Perform the protected action only after redemption succeeds.
    Ok(format!("Welcome, {name}!"))
}

#[component]
fn Join() -> Element {
    let altcha = use_altcha(get_challenge);
    let mut name = use_signal(String::new);
    let mut pending = use_signal(|| false);
    let mut message = use_signal(String::new);

    let submit = move |event: FormEvent| async move {
        event.prevent_default();
        if pending() {
            return;
        }
        pending.set(true);
        message.set("Verifying…".into());
        let reply = match altcha.solved().await {
            Ok(payload) => {
                let result = join(name(), payload).await;
                // Even if the response was lost, the server may have spent the challenge.
                altcha.refresh();
                result.unwrap_or_else(|_| "Could not join. Please try again.".into())
            }
            Err(_) => "Could not solve the challenge. Please try again.".into(),
        };
        message.set(reply);
        pending.set(false);
    };

    rsx! {
        form { onsubmit: submit,
            label {
                "Name "
                input {
                    required: true,
                    disabled: pending(),
                    value: "{name}",
                    oninput: move |event| name.set(event.value()),
                }
            }
            button { disabled: pending() || name().trim().is_empty(), "Join" }
            p { role: "status", "{message}" }
        }
    }
}
