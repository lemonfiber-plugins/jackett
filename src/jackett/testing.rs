//! What the tests share: Jackett's Torznab capabilities as a Jackett at the pinned digest
//! answered them, and Jackett at an address of its own.

use std::sync::Arc;

use lemonfiber_ports::http::Http;

use super::Jackett;

/// Where Jackett answers in the tests.
pub const AT: &str = "http://jackett:9117";

/// The password the tests hold.
pub const PASSWORD: &str = "0123456789abcdef0123456789abcdef";

/// Holding one indexer, serving films and television.
pub const HOLDING_ONE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<caps>
  <server title="Jackett" />
  <limits default="1000" max="1000" />
  <searching>
    <search available="yes" supportedParams="q" />
    <tv-search available="yes" supportedParams="q,season,ep" />
    <movie-search available="yes" supportedParams="q" />
    <music-search available="no" supportedParams="q" />
    <audio-search available="no" supportedParams="q" />
    <book-search available="no" supportedParams="q" />
  </searching>
  <categories>
    <category id="2000" name="Movies" />
    <category id="5000" name="TV" />
  </categories>
</caps>"#;

/// Holding no indexer.
pub const HOLDING_NONE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<caps>
  <server title="Jackett" />
  <limits default="1000" max="1000" />
  <searching>
    <search available="yes" supportedParams="q" />
    <tv-search available="no" supportedParams="q" />
    <movie-search available="no" supportedParams="q" />
    <music-search available="no" supportedParams="q" />
    <audio-search available="no" supportedParams="q" />
    <book-search available="no" supportedParams="q" />
  </searching>
  <categories />
</caps>"#;

/// Asked with a key that is not its own.
pub const WRONG_KEY: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<error code="100" description="Invalid API Key" />"#;

/// Jackett asked through `http`, signed in to with [`PASSWORD`].
pub fn jackett(http: Arc<dyn Http>) -> Jackett {
    Jackett::new(http, AT.to_owned(), Arc::new(PASSWORD.to_owned()))
}
