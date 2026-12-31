//! Jackett as an indexer source. Its own API answers only behind the password on its web
//! interface, which the adapter sets to the one lemonfiber minted where Jackett holds none,
//! and signs in with; behind it Jackett answers its key and its release. The Torznab API it
//! hands on is the one Jackett serves for every indexer it holds at once, with each
//! category those indexers serve.

pub mod caps;

#[cfg(test)]
pub(crate) mod testing;

use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use lemonfiber_adapter_kit::credential::Holding;
use lemonfiber_ports::http::{Http, Method, Request, Response};
use lemonfiber_ports::service::{Failure, Identity, Sourcing, TorznabApi};
use serde::Deserialize;

/// What a failure names Jackett as.
pub const SERVICE: &str = "jackett";

/// The name Jackett gives itself.
pub const NAME: &str = "Jackett";

/// Where Jackett answers whether it is up.
const HEALTH: &str = "/health";

/// What Jackett answers there while it is up.
const UP: &str = "OK";

/// Where Jackett answers its settings, its key and its release among them, to a caller
/// signed in to its web interface.
const SETTINGS: &str = "/api/v2.0/server/config";

/// Where Jackett takes the password on its web interface.
const PASSWORD: &str = "/api/v2.0/server/AdminPassword";

/// Where Jackett signs a caller in to its web interface with that password.
const SIGN_IN: &str = "/UI/Dashboard";

/// The Torznab API Jackett serves for every indexer it holds at once.
pub const TORZNAB: &str = "/api/v2.0/indexers/all/results/torznab";

/// Where that API answers, beneath it, as a Torznab client asks it.
const API: &str = "/api";

/// How long Jackett is waited for.
const PATIENCE: Duration = Duration::from_secs(10);

/// Why Jackett's Torznab API is not handed on while it holds no indexer.
pub const NO_INDEXER: &str =
    "Jackett holds no indexer, so its Torznab API serves no category until one is added in Jackett";

/// What Jackett answers on its health path.
#[derive(Deserialize)]
struct Health {
    status: String,
}

/// What Jackett answers about itself behind its password.
#[derive(Deserialize)]
struct Settings {
    #[serde(default)]
    api_key: String,
    #[serde(default)]
    app_version: String,
    #[serde(default)]
    password: String,
}

/// Jackett, as the adapter reaches it.
pub struct Jackett {
    http: Arc<dyn Http>,
    at: String,
    password: Arc<dyn Holding>,
}

impl Jackett {
    /// Jackett at `at`, asked through `http`, signed in to with the password `password`
    /// holds.
    #[must_use]
    pub fn new(http: Arc<dyn Http>, at: String, password: Arc<dyn Holding>) -> Self {
        Self { http, at, password }
    }

    /// Whether Jackett answers that it is up.
    pub async fn answers(&self) -> bool {
        let Ok(answer) = self.sent(Method::Get, HEALTH, Vec::new(), None).await else {
            return false;
        };
        answer.status == 200
            && serde_json::from_str::<Health>(&answer.body).is_ok_and(|said| said.status == UP)
    }

    /// Jackett's web interface behind the password lemonfiber minted: set to it where
    /// Jackett holds none, and signed in to.
    ///
    /// # Errors
    ///
    /// [`Failure::Unauthorised`] where Jackett holds another password, and the failure
    /// asking it otherwise.
    pub async fn secure(&self) -> Result<(), Failure> {
        self.settings().await.map(|_| ())
    }

    /// Jackett's settings, signed in to with the password lemonfiber minted, which is set
    /// first where Jackett holds none.
    async fn settings(&self) -> Result<Settings, Failure> {
        let settings = if let Some(settings) = self.read_settings().await? {
            settings
        } else {
            self.sign_in().await?;
            self.read_settings().await?.ok_or_else(unauthorised)?
        };
        if settings.password.is_empty() {
            self.set_password().await?;
        }
        Ok(settings)
    }

    /// Jackett's settings, or nothing where the caller is not signed in.
    async fn read_settings(&self) -> Result<Option<Settings>, Failure> {
        let answer = self.sent(Method::Get, SETTINGS, Vec::new(), None).await?;
        match answer.status {
            200 => serde_json::from_str(&answer.body)
                .map(Some)
                .map_err(|_| refused("Jackett answered its settings unreadably")),
            401 => Ok(None),
            status => Err(refused(&format!(
                "Jackett answered {status} for its settings"
            ))),
        }
    }

    /// Sign in to Jackett's web interface with the password lemonfiber minted, which
    /// Jackett takes from anybody while it holds none.
    async fn sign_in(&self) -> Result<(), Failure> {
        let form = format!("password={}", encoded(&self.held()?));
        let answer = self
            .sent(
                Method::Post,
                SIGN_IN,
                vec![(
                    "Content-Type".to_owned(),
                    "application/x-www-form-urlencoded".to_owned(),
                )],
                Some(form),
            )
            .await?;
        if answer.status == 302 {
            Ok(())
        } else {
            Err(refused(&format!(
                "Jackett answered {} to signing in",
                answer.status
            )))
        }
    }

    /// Set the password lemonfiber minted on Jackett's web interface.
    async fn set_password(&self) -> Result<(), Failure> {
        let body = serde_json::Value::String(self.held()?).to_string();
        let answer = self
            .sent(
                Method::Post,
                PASSWORD,
                vec![("Content-Type".to_owned(), "application/json".to_owned())],
                Some(body),
            )
            .await?;
        if answer.is_success() {
            Ok(())
        } else {
            Err(refused(&format!(
                "Jackett answered {} to taking its password",
                answer.status
            )))
        }
    }

    /// The password lemonfiber minted.
    fn held(&self) -> Result<String, Failure> {
        self.password.key().map_err(|why| refused(&why))
    }

    /// Ask Jackett `method` at `path` with `headers` and `body`; unavailable where nothing
    /// answered.
    async fn sent(
        &self,
        method: Method,
        path: &str,
        headers: Vec<(String, String)>,
        body: Option<String>,
    ) -> Result<Response, Failure> {
        self.http
            .send(&Request {
                method,
                url: format!("{}{path}", self.at),
                headers,
                body,
                pinned: None,
                deadline: Some(PATIENCE),
            })
            .await
            .map_err(|_| unavailable())
    }
}

#[async_trait]
impl Sourcing for Jackett {
    async fn identity(&self) -> Result<Identity, Failure> {
        let settings = self.settings().await?;
        if settings.app_version.is_empty() {
            return Err(refused("Jackett answered no release"));
        }
        Ok(Identity {
            name: NAME.to_owned(),
            version: settings.app_version,
        })
    }

    async fn torznab(&self) -> Result<TorznabApi, Failure> {
        let settings = self.settings().await?;
        if settings.api_key.is_empty() {
            return Err(refused("Jackett answered no key"));
        }
        let answer = self
            .sent(
                Method::Get,
                &format!(
                    "{TORZNAB}{API}?t=caps&apikey={}",
                    encoded(&settings.api_key)
                ),
                Vec::new(),
                None,
            )
            .await?;
        if answer.status != 200 {
            return Err(refused(&format!(
                "Jackett answered {} for its Torznab capabilities",
                answer.status
            )));
        }
        let categories = caps::categories(&answer.body).map_err(|why| refused(&why))?;
        if categories.is_empty() {
            return Err(Failure::Unsupported {
                service: SERVICE.to_owned(),
                detail: NO_INDEXER.to_owned(),
                behind: None,
            });
        }
        Ok(TorznabApi {
            url: format!("{}{TORZNAB}", self.at),
            api_key: settings.api_key,
            categories,
        })
    }
}

/// `value` as a form field or a query parameter carries it: every byte but the
/// unreserved ones written as `%XX`.
fn encoded(value: &str) -> String {
    value
        .bytes()
        .map(|byte| {
            if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
                char::from(byte).to_string()
            } else {
                format!("%{byte:02X}")
            }
        })
        .collect()
}

/// Jackett holding a password other than the one lemonfiber minted.
fn unauthorised() -> Failure {
    Failure::Unauthorised {
        service: SERVICE.to_owned(),
    }
}

/// A refusal saying `detail`.
fn refused(detail: &str) -> Failure {
    Failure::Refused {
        service: SERVICE.to_owned(),
        detail: detail.to_owned(),
    }
}

/// Jackett not answering.
fn unavailable() -> Failure {
    Failure::Unavailable {
        service: SERVICE.to_owned(),
    }
}

#[cfg(test)]
mod tests;
