use serde::{Deserialize, Serialize};

/// The most work the page may ask for: PBKDF2 iterations per attempt.
pub const MAX_COST: u32 = 200_000;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Outcome {
    Joined { name: String, counter: u32 },
    Refused { reason: String },
}
