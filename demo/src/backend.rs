//! Challenge policy shared by the native server and the Cloudflare Worker.

use altcha_server::{RedeemError, Refusal, ReplayStore, Verifier};

use crate::api::{MAX_COST, Outcome};

pub fn random_key() -> String {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes).expect("secure random bytes");
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

pub fn verifier(key: &str, cost: u32) -> Verifier {
    Verifier::new(key, cost.clamp(1, MAX_COST))
        .expect("a key and a cost")
        .ttl_secs(5 * 60)
}

pub async fn join<S: ReplayStore>(
    key: &str,
    store: &S,
    name: &str,
    altcha: &str,
) -> Result<Outcome, S::Error> {
    // Only issuance uses the configured cost. Redemption uses the signed cost.
    let verifier = verifier(key, 1);
    verifier.forget_expired(store).await?;
    Ok(match verifier.redeem(store, altcha).await {
        Ok(payload) => Outcome::Joined {
            name: name.trim().to_owned(),
            counter: payload.solution.counter,
        },
        Err(RedeemError::Refused(why)) => Outcome::Refused {
            reason: reason(&why),
        },
        Err(RedeemError::Store(error)) => return Err(error),
    })
}

fn reason(why: &Refusal) -> String {
    match why {
        Refusal::Malformed(e) => format!("it isn't a payload: {e}"),
        Refusal::NoExpiry => "the challenge never expires, so it could be replayed forever".into(),
        Refusal::Signature => {
            "the signature doesn't match: the challenge was changed, or isn't this server's".into()
        }
        Refusal::Replayed => "it was already used: a replay".into(),
        other => other.to_string(),
    }
}
