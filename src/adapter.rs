//! What this adapter says it is, and the kit that serves its contract.

use std::sync::Arc;

use lemonfiber_adapter_kit::{Kit, Readiness};
use lemonfiber_contract::adapter::{About, Release, Statement};
use lemonfiber_contract::capabilities::indexer;
use lemonfiber_contract::{Reasoned, Spoken};

use crate::jackett::Jackett;

/// Where Jackett answers, by its service id and the port it listens on.
pub const ADDRESS: &str = "http://jackett:9117";

/// The upstream this adapter fronts, as its project names itself.
pub const UPSTREAM: &str = "Jackett";

include!(concat!(env!("OUT_DIR"), "/fronted.rs"));

/// The minor of `indexer.source` this adapter knows every operation and field up to.
const INDEXER_SOURCE_MINOR: u32 = 0;

/// Why no recording shows Jackett's Torznab API handed on.
const RECORDED_FRESH: &str =
    "A fresh Jackett holds no indexer, so no recording shows its Torznab API handed on.";

/// Each contract this adapter speaks, offering every operation of it.
const SPEAKS: &[Spoken] = &[
    indexer::source::speaking(INDEXER_SOURCE_MINOR).unshown(&[Reasoned {
        operation: indexer::source::torznab::OPERATION,
        why: RECORDED_FRESH,
    }]),
];

/// What this adapter states of itself: what it speaks and offers, and the release it supports.
fn statement() -> Statement {
    Statement {
        speaks: SPEAKS,
        upstream: UPSTREAM,
        releases: vec![Release {
            version: RELEASE.to_owned(),
            digest: DIGEST.to_owned(),
        }],
    }
}

/// What this adapter says it is.
#[must_use]
pub fn about() -> About {
    statement().about()
}

/// The contract, served from `jackett` under `key`, ready while Jackett answers.
#[must_use]
pub fn kit(key: String, jackett: Arc<Jackett>) -> Kit {
    let asked = Arc::clone(&jackett);
    let ready: Readiness = Arc::new(move || {
        let asked = Arc::clone(&asked);
        Box::pin(async move { asked.answers().await })
    });
    Kit::new(key, statement())
        .ready_when(ready)
        .serving(indexer::source::served(jackett))
}

#[cfg(test)]
mod tests;
