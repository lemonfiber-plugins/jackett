use super::categories;
use crate::jackett::testing::{HOLDING_NONE, HOLDING_ONE, WRONG_KEY};

const NESTED: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<caps>
  <server title="Jackett" />
  <categories>
    <category id="5000" name="TV">
      <subcat id="5040" name="TV/HD" />
      <subcat id="5030" name="TV/SD" />
    </category>
    <category id="2000" name="Movies">
      <subcat id="2040" name="Movies/HD" />
    </category>
    <category id="100001" name="TV">
      <subcat id="5040" name="TV/HD" />
    </category>
  </categories>
</caps>"#;

#[test]
fn every_category_an_indexer_serves_is_read_by_number() {
    assert_eq!(categories(HOLDING_ONE), Ok(vec![2000, 5000]));
}

#[test]
fn a_parent_s_subcategories_are_read_with_it_each_once_and_in_order() {
    assert_eq!(
        categories(NESTED),
        Ok(vec![2000, 2040, 5000, 5030, 5040, 100_001])
    );
}

#[test]
fn a_jackett_holding_no_indexer_names_no_category() {
    assert_eq!(categories(HOLDING_NONE), Ok(Vec::new()));
}

#[test]
fn an_error_is_refused_in_jackett_s_words() {
    assert_eq!(
        categories(WRONG_KEY),
        Err("Jackett refused its Torznab capabilities: Invalid API Key".to_owned())
    );
}

#[test]
fn what_is_not_its_capabilities_is_refused() {
    assert_eq!(
        categories("<rss />"),
        Err("Jackett answered <rss> for its Torznab capabilities".to_owned())
    );
    assert_eq!(
        categories("not xml"),
        Err("Jackett answered its Torznab capabilities unreadably".to_owned())
    );
    assert_eq!(
        categories(r#"<caps><categories><category id="movies" /></categories></caps>"#),
        Err("Jackett named a category by no number".to_owned())
    );
}
