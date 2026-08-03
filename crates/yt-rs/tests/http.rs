//! Transport-level tests: what actually goes on the wire and what comes back.
//! One test per shape the three helpers on `YoutrackClient` can produce.

use serde_json::json;
use wiremock::matchers::{body_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};
use yt_rs::{
    Article, AuthorizationFlow, FieldsQuery, ListParams, MutationParams, YoutrackClient,
    YoutrackError,
};

fn client(server: &MockServer) -> YoutrackClient {
    YoutrackClient::new(
        reqwest::Client::new(),
        &server.uri(),
        AuthorizationFlow::PermanentBearerToken("tkn".into()),
    )
    .unwrap()
}

fn fields() -> FieldsQuery {
    FieldsQuery::from(vec!["id".to_string(), "summary".into()])
}

#[tokio::test]
async fn get_sends_bearer_and_fields_query() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/articles/42-1"))
        .and(header("authorization", "Bearer tkn"))
        .and(query_param("fields", "$type,id,summary"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "$type": "Article", "id": "42-1", "summary": "Onboarding"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let article = client(&server).articles_api().get("42-1", Some(fields())).await.unwrap();
    assert_eq!(article.summary.as_deref(), Some("Onboarding"));
}

#[tokio::test]
async fn list_params_reach_the_wire_as_top_and_skip() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/articles"))
        .and(query_param("$top", "10"))
        .and(query_param("$skip", "20"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    let articles =
        client(&server).articles_api().list(ListParams::default().top(10).skip(20)).await.unwrap();
    assert!(articles.is_empty());
}

#[tokio::test]
async fn post_sends_json_body_alongside_query() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/articles"))
        .and(query_param("muteUpdateNotifications", "true"))
        .and(body_json(json!({ "summary": "Draft" })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "$type": "Article", "id": "42-2", "summary": "Draft"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let created = client(&server)
        .articles_api()
        .create(
            &Article { summary: Some("Draft".into()), ..Default::default() },
            MutationParams::default().mute(true),
        )
        .await
        .unwrap();
    assert_eq!(created.id.as_deref(), Some("42-2"));
}

#[tokio::test]
async fn delete_accepts_an_empty_body() {
    let server = MockServer::start().await;
    Mock::given(method("DELETE"))
        .and(path("/api/articles/42-1/tags/5-1"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;

    client(&server).articles_api().tags_api("42-1").remove("5-1").await.unwrap();
}

#[tokio::test]
async fn client_error_with_youtrack_json_becomes_api_error() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/articles/nope"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "error": "Not Found", "error_description": "Entity with id nope not found"
        })))
        .mount(&server)
        .await;

    let err = client(&server).articles_api().get("nope", None).await.unwrap_err();
    match err {
        YoutrackError::ApiError(e) => assert_eq!(e.error, "Not Found"),
        other => panic!("expected ApiError, got {other:?}"),
    }
}

#[tokio::test]
async fn non_youtrack_error_body_keeps_status_and_text() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/articles"))
        .respond_with(ResponseTemplate::new(502).set_body_string("<html>bad gateway</html>"))
        .mount(&server)
        .await;

    let err = client(&server).articles_api().list(ListParams::default()).await.unwrap_err();
    match err {
        YoutrackError::UnexpectedStatus { status, body } => {
            assert_eq!(status, 502);
            assert!(body.contains("bad gateway"));
        }
        other => panic!("expected UnexpectedStatus, got {other:?}"),
    }
}
