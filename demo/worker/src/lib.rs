//! Cloudflare serves the SPA. All API requests go to one Durable Object so
//! issuing and redeeming use the same key and replay store across isolates.

use altcha_server::ReplayStore;
use serde::Deserialize;
use worker::{js_sys::Reflect, wasm_bindgen::JsCast, *};

#[path = "../../src/api.rs"]
mod api;
#[path = "../../src/backend.rs"]
mod backend;

#[event(fetch)]
async fn fetch(req: Request, env: Env, ctx: Context) -> Result<Response> {
    if !req.path().starts_with("/api/") {
        return env.assets("ASSETS")?.fetch_request(req).await;
    }
    if req.method() != Method::Post {
        return Response::error("Expected POST", 405);
    }

    // ctx.exports.Demo is a LoopbackDurableObjectNamespace, not an Env binding.
    let exports = Reflect::get(ctx.as_ref(), &"exports".into())?;
    let demo: ObjectNamespace = Reflect::get(&exports, &"Demo".into())?.unchecked_into();
    demo.get_by_name("demo")?.fetch_with_request(req).await
}

#[durable_object]
pub struct Demo {
    key: String,
    sql: SqlStorage,
}

impl DurableObject for Demo {
    fn new(state: State, _env: Env) -> Self {
        let sql = state.storage().sql();
        let key = initialize(&sql).expect("initialize demo storage");
        Self { key, sql }
    }

    async fn fetch(&self, mut req: Request) -> Result<Response> {
        #[derive(Deserialize)]
        struct Challenge {
            cost: u32,
        }
        #[derive(Deserialize)]
        struct Join {
            name: String,
            altcha: String,
        }

        match req.path().as_str() {
            "/api/challenge" => {
                let Ok(Challenge { cost }) = req.json().await else {
                    return Response::error("Invalid challenge request", 400);
                };
                let challenge = backend::verifier(&self.key, cost)
                    .challenge()
                    .map_err(|e| Error::RustError(e.to_string()))?;
                Response::from_json(&challenge)
            }
            "/api/join" => {
                let Ok(Join { name, altcha }) = req.json().await else {
                    return Response::error("Invalid join request", 400);
                };
                Response::from_json(&backend::join(&self.key, self, &name, &altcha).await?)
            }
            _ => Response::error("Not found", 404),
        }
    }
}

// Keep the signing key across hibernation and redeploys, alongside the nonces.
fn initialize(sql: &SqlStorage) -> Result<String> {
    #[derive(Deserialize)]
    struct Key {
        secret: String,
    }
    sql.exec(
        "CREATE TABLE IF NOT EXISTS redeemed (nonce TEXT PRIMARY KEY, expires_at INTEGER NOT NULL);
         CREATE TABLE IF NOT EXISTS signing_key (id INTEGER PRIMARY KEY, secret TEXT NOT NULL)",
        None,
    )?;
    sql.exec(
        "INSERT OR IGNORE INTO signing_key VALUES (1, ?)",
        vec![backend::random_key().into()],
    )?;
    let key: Key = sql
        .exec("SELECT secret FROM signing_key WHERE id = 1", None)?
        .one()?;
    Ok(key.secret)
}

impl ReplayStore for Demo {
    type Error = Error;

    async fn redeem(&self, nonce: &str, expires_at: i64) -> Result<bool> {
        let insert = self.sql.exec(
            "INSERT OR IGNORE INTO redeemed VALUES (?, ?)",
            vec![nonce.into(), expires_at.into()],
        )?;
        Ok(insert.rows_written() != 0)
    }

    async fn forget_expired(&self, now: i64) -> Result<()> {
        self.sql.exec(
            "DELETE FROM redeemed WHERE expires_at < ?",
            vec![now.into()],
        )?;
        Ok(())
    }
}
