use std::sync::Arc;

use lemonfiber_adapter_kit::credential::Upstream;
use lemonfiber_fixtures::http::{Answer, Fake};
use lemonfiber_ports::http::Method;
use lemonfiber_ports::service::{Failure, Sourcing as _};

use super::testing::{jackett, AT, HOLDING_NONE, HOLDING_ONE, PASSWORD, WRONG_KEY};
use super::{encoded, Jackett, NO_INDEXER, PASSWORD as TAKES_PASSWORD, SETTINGS, SIGN_IN, TORZNAB};

const KEY: &str = "abcdefghijklmnopqrstuvwxyz012345";

fn settings(hashed: &str, version: &str, key: &str) -> Answer {
    Answer::reply(
        200,
        format!(
            r#"{{"notices":[],"port":9117,"external":true,"api_key":"{key}","password":"{hashed}","app_version":"{version}","can_run_netcore":false}}"#
        ),
    )
}

fn guarded() -> Answer {
    settings("3c9f1a2b4d", "v0.25.188", KEY)
}

fn caps(answer: Answer) -> (Method, &'static str, Vec<Answer>) {
    (Method::Get, "/results/torznab/api", vec![answer])
}

fn detail(failure: Result<impl std::fmt::Debug, Failure>) -> String {
    match failure {
        Err(Failure::Refused { detail, .. }) => detail,
        other => format!("{other:?}"),
    }
}

#[tokio::test]
async fn it_names_itself_and_the_release_jackett_answers_once_signed_in() {
    let fake = Fake::by_route_in_turn(vec![(Method::Get, SETTINGS, vec![guarded()])]);
    let said = jackett(fake.clone()).identity().await;
    assert_eq!(
        said.map(|said| (said.name, said.version)).ok(),
        Some(("Jackett".to_owned(), "v0.25.188".to_owned()))
    );
    assert_eq!(fake.requests().len(), 1);
}

#[tokio::test]
async fn a_caller_not_signed_in_signs_in_with_the_password_lemonfiber_minted() {
    let fake = Fake::by_route_in_turn(vec![
        (
            Method::Get,
            SETTINGS,
            vec![Answer::reply(401, ""), guarded()],
        ),
        (Method::Post, SIGN_IN, vec![Answer::reply(302, "")]),
    ]);
    assert!(jackett(fake.clone()).secure().await.is_ok());
    let signed = fake
        .requests()
        .into_iter()
        .find(|request| request.url == format!("{AT}{SIGN_IN}"));
    assert_eq!(
        signed.as_ref().and_then(|request| request.body.clone()),
        Some(format!("password={PASSWORD}"))
    );
    assert!(signed.is_some_and(|request| request.headers.contains(&(
        "Content-Type".to_owned(),
        "application/x-www-form-urlencoded".to_owned()
    ))));
}

#[tokio::test]
async fn a_jackett_holding_no_password_is_given_the_one_lemonfiber_minted() {
    let fake = Fake::by_route_in_turn(vec![
        (Method::Get, SETTINGS, vec![settings("", "v0.25.188", KEY)]),
        (Method::Post, TAKES_PASSWORD, vec![Answer::reply(204, "")]),
    ]);
    assert!(jackett(fake.clone()).secure().await.is_ok());
    let set = fake
        .requests()
        .into_iter()
        .find(|request| request.url == format!("{AT}{TAKES_PASSWORD}"));
    assert_eq!(
        set.and_then(|request| request.body),
        Some(format!("\"{PASSWORD}\""))
    );
}

#[tokio::test]
async fn a_jackett_holding_another_password_is_unauthorised() {
    let fake = Fake::by_route_in_turn(vec![
        (
            Method::Get,
            SETTINGS,
            vec![Answer::reply(401, ""), Answer::reply(401, "")],
        ),
        (Method::Post, SIGN_IN, vec![Answer::reply(302, "")]),
    ]);
    assert!(matches!(
        jackett(fake).secure().await,
        Err(Failure::Unauthorised { .. })
    ));
}

#[tokio::test]
async fn what_jackett_answers_out_of_turn_is_refused_in_its_words() {
    let cases = vec![
        (
            vec![
                (Method::Get, SETTINGS, vec![Answer::reply(401, "")]),
                (Method::Post, SIGN_IN, vec![Answer::reply(200, "")]),
            ],
            "Jackett answered 200 to signing in",
        ),
        (
            vec![(Method::Get, SETTINGS, vec![Answer::reply(500, "")])],
            "Jackett answered 500 for its settings",
        ),
        (
            vec![(Method::Get, SETTINGS, vec![Answer::reply(200, "<html>")])],
            "Jackett answered its settings unreadably",
        ),
        (
            vec![
                (Method::Get, SETTINGS, vec![settings("", "v0.25.188", KEY)]),
                (Method::Post, TAKES_PASSWORD, vec![Answer::reply(400, "")]),
            ],
            "Jackett answered 400 to taking its password",
        ),
    ];
    for (routes, said) in cases {
        assert_eq!(
            detail(jackett(Fake::by_route_in_turn(routes)).secure().await),
            said
        );
    }
}

#[tokio::test]
async fn a_jackett_not_answering_is_unavailable() {
    assert!(matches!(
        jackett(Fake::silent()).identity().await,
        Err(Failure::Unavailable { .. })
    ));
}

#[tokio::test]
async fn no_password_held_is_refused_before_jackett_is_asked_with_one() {
    let fake = Fake::by_route_in_turn(vec![(Method::Get, SETTINGS, vec![Answer::reply(401, "")])]);
    let unheld = Jackett::new(
        fake.clone(),
        AT.to_owned(),
        Arc::new(Upstream::in_directory(
            &std::env::temp_dir().join("jackett-adapter-holds-nothing"),
            "password",
        )),
    );
    assert!(detail(unheld.secure().await).contains("upstream.json"));
    assert_eq!(fake.requests().len(), 1);
}

#[tokio::test]
async fn a_jackett_answering_no_release_is_refused() {
    let fake = Fake::by_route_in_turn(vec![(
        Method::Get,
        SETTINGS,
        vec![settings("3c9f1a2b4d", "", KEY)],
    )]);
    assert_eq!(
        detail(jackett(fake).identity().await),
        "Jackett answered no release"
    );
}

#[tokio::test]
async fn the_torznab_api_of_every_indexer_jackett_holds_is_handed_on_with_its_key() {
    let fake = Fake::by_route_in_turn(vec![
        (Method::Get, SETTINGS, vec![guarded()]),
        caps(Answer::served(200, "application/rss+xml", HOLDING_ONE)),
    ]);
    let api = jackett(fake.clone()).torznab().await;
    assert_eq!(
        api.map(|api| (api.url, api.api_key, api.categories)).ok(),
        Some((format!("{AT}{TORZNAB}"), KEY.to_owned(), vec![2000, 5000]))
    );
    assert!(fake
        .requests()
        .iter()
        .any(|request| request.url == format!("{AT}{TORZNAB}/api?t=caps&apikey={KEY}")));
}

#[tokio::test]
async fn a_jackett_holding_no_indexer_hands_on_nothing_and_says_why() {
    let fake = Fake::by_route_in_turn(vec![
        (Method::Get, SETTINGS, vec![guarded()]),
        caps(Answer::served(200, "application/rss+xml", HOLDING_NONE)),
    ]);
    assert!(matches!(
        jackett(fake).torznab().await,
        Err(Failure::Unsupported { detail, .. }) if detail == NO_INDEXER
    ));
}

#[tokio::test]
async fn capabilities_jackett_refuses_or_answers_unreadably_are_refused() {
    let cases = vec![
        (
            Answer::served(200, "application/xml", WRONG_KEY),
            "Jackett refused its Torznab capabilities: Invalid API Key",
        ),
        (
            Answer::reply(500, ""),
            "Jackett answered 500 for its Torznab capabilities",
        ),
    ];
    for (answer, said) in cases {
        let fake =
            Fake::by_route_in_turn(vec![(Method::Get, SETTINGS, vec![guarded()]), caps(answer)]);
        assert_eq!(detail(jackett(fake).torznab().await), said);
    }
}

#[tokio::test]
async fn a_jackett_answering_no_key_is_refused_before_its_capabilities_are_asked() {
    let fake = Fake::by_route_in_turn(vec![(
        Method::Get,
        SETTINGS,
        vec![settings("3c9f1a2b4d", "v0.25.188", "")],
    )]);
    assert_eq!(
        detail(jackett(fake.clone()).torznab().await),
        "Jackett answered no key"
    );
    assert_eq!(fake.requests().len(), 1);
}

#[tokio::test]
async fn it_answers_while_jackett_says_it_is_up() {
    assert!(
        jackett(Fake::always(Answer::reply(200, r#"{"status":"OK"}"#)))
            .answers()
            .await
    );
    for down in [
        Fake::silent(),
        Fake::always(Answer::reply(503, r#"{"status":"OK"}"#)),
        Fake::always(Answer::reply(200, r#"{"status":"starting"}"#)),
        Fake::always(Answer::reply(200, "OK")),
    ] {
        assert!(!jackett(down).answers().await);
    }
}

#[test]
fn a_value_is_carried_with_every_reserved_byte_escaped() {
    assert_eq!(encoded("aZ09-_.~+/= &"), "aZ09-_.~%2B%2F%3D%20%26");
}
