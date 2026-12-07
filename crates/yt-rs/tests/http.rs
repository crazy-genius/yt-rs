//! Transport-level tests: what actually goes on the wire and what comes back.
//! One test per shape the three helpers on `YouTrackClient` can produce.

use futures_util::TryStreamExt;
use serde_json::json;
use wiremock::matchers::{body_json, header, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};
use yt_rs::{
    ActivityParams, Article, AuthorizationFlow, FieldsQuery, ListParams, MutationParams, Project,
    WorkItemSearchParams, YouTrackClient, YouTrackError, command_for,
};

fn client(server: &MockServer) -> YouTrackClient {
    YouTrackClient::new(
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

/// `TagsApi` and `ReactionsApi` are shared between issues and articles, so each
/// parent has to hand them the right base path. The article side of both is
/// covered by `delete_accepts_an_empty_body` and the reaction test below.
#[tokio::test]
async fn shared_tags_client_builds_the_issue_path() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/issues/2-42/tags"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    client(&server).issues_api().tags_api("2-42").list(ListParams::default()).await.unwrap();
}

#[tokio::test]
async fn shared_reactions_client_builds_both_parent_paths() {
    let server = MockServer::start().await;
    for p in
        ["/api/issues/2-42/comments/4-7/reactions", "/api/articles/42-1/comments/4-7/reactions"]
    {
        Mock::given(method("GET"))
            .and(path(p))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
            .expect(1)
            .mount(&server)
            .await;
    }

    let c = client(&server);
    c.issues_api()
        .comments_api("2-42")
        .reactions_api("4-7")
        .list(ListParams::default())
        .await
        .unwrap();
    c.articles_api()
        .comments_api("42-1")
        .reactions_api("4-7")
        .list(ListParams::default())
        .await
        .unwrap();
}

/// YouTrack spells this path `timetracking`, unlike the camelCase everywhere else.
#[tokio::test]
async fn user_time_tracking_profile_path_is_all_lowercase() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/users/1-1/profiles/timetracking"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "$type": "TimeTrackingUserProfile"
        })))
        .expect(1)
        .mount(&server)
        .await;

    client(&server).users_api().profiles_api("1-1").time_tracking(None).await.unwrap();
}

#[tokio::test]
async fn project_create_passes_the_template_parameter() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/admin/projects"))
        .and(query_param("template", "kanban"))
        .and(query_param("fields", "$type,id,summary"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "$type": "Project", "id": "0-5"
        })))
        .expect(1)
        .mount(&server)
        .await;

    let project = client(&server)
        .projects_api()
        .create(&Project::default(), Some("kanban"), Some(fields()))
        .await
        .unwrap();
    assert_eq!(project.id.as_deref(), Some("0-5"));
}

#[tokio::test]
async fn nested_project_settings_path_reaches_work_item_types() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/admin/projects/0-5/timeTrackingSettings/workItemTypes"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    let types = client(&server)
        .projects_api()
        .time_tracking_api("0-5")
        .work_item_types_api()
        .list(ListParams::default())
        .await
        .unwrap();
    assert!(types.is_empty());
}

#[tokio::test]
async fn command_assist_posts_to_its_own_path() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/commands/assist"))
        .and(body_json(json!({
            "query": "state ",
            "issues": [{ "idReadable": "DEMO-1" }]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "$type": "CommandList", "query": "state "
        })))
        .expect(1)
        .mount(&server)
        .await;

    let assisted = client(&server)
        .commands_api()
        .assist(&command_for("state ", vec!["DEMO-1".into()]), None)
        .await
        .unwrap();
    assert_eq!(assisted.query.as_deref(), Some("state "));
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
    assert_eq!(err.status(), Some(reqwest::StatusCode::NOT_FOUND));
    match err {
        YouTrackError::Api { status, error } => {
            assert_eq!(status, 404);
            assert_eq!(error.error, "Not Found");
        }
        other => panic!("expected Api, got {other:?}"),
    }
}

/// 400, 403 and 404 must stay distinguishable whether or not the body is
/// YouTrack JSON, and through the same `status()` call.
#[tokio::test]
async fn status_survives_for_every_client_error_shape() {
    let server = MockServer::start().await;
    let yt = |e: &str| json!({ "error": e, "error_description": "x" });
    for (id, resp) in [
        ("bad", ResponseTemplate::new(400).set_body_json(yt("bad_request"))),
        ("denied", ResponseTemplate::new(403).set_body_json(yt("Forbidden"))),
        ("gone", ResponseTemplate::new(404).set_body_json(yt("Not Found"))),
        ("proxy", ResponseTemplate::new(403).set_body_string("<html>denied</html>")),
    ] {
        Mock::given(path(format!("/api/articles/{id}"))).respond_with(resp).mount(&server).await;
    }

    let c = client(&server);
    let articles = c.articles_api();
    for (id, want) in [("bad", 400), ("denied", 403), ("gone", 404), ("proxy", 403)] {
        let err = articles.get(id, None).await.unwrap_err();
        assert_eq!(err.status().map(|s| s.as_u16()), Some(want), "id {id}: {err:?}");
    }
    let err = articles.get("..", None).await.unwrap_err();
    assert_eq!(err.status(), None, "no request was sent");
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
        YouTrackError::UnexpectedStatus { status, body } => {
            assert_eq!(status, 502);
            assert!(body.contains("bad gateway"));
        }
        other => panic!("expected UnexpectedStatus, got {other:?}"),
    }
}

/// The global tag catalogue and the entity-scoped client share a name in prose
/// but not a path — this pins the catalogue side.
#[tokio::test]
async fn global_tags_list_sends_the_name_filter() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/tags"))
        .and(query_param("query", "release"))
        .and(query_param("$top", "5"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    client(&server).tags_api().list(Some("release"), ListParams::default().top(5)).await.unwrap();
}

#[tokio::test]
async fn agile_sprints_nest_under_their_board() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/agiles/98-1/sprints"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    client(&server).agiles_api().sprints_api("98-1").list(ListParams::default()).await.unwrap();
}

/// `issueQuery` exists only on the global feed; the builder is shared with the
/// issue-scoped one, so this pins that it reaches the wire here.
#[tokio::test]
async fn global_activities_send_issue_query_and_categories() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/activities"))
        .and(query_param("issueQuery", "project: DEMO"))
        .and(query_param("categories", "CommentsCategory"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    client(&server)
        .activities_api()
        .list(ActivityParams::default().issue_query("project: DEMO").category("CommentsCategory"))
        .await
        .unwrap();
}

#[tokio::test]
async fn work_item_report_repeats_authors_and_spells_date_bounds() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/workItems"))
        .and(query_param("startDate", "2026-01-01"))
        .and(query_param("createdStart", "1000"))
        .and(query_param("createdEnd", "2000"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    client(&server)
        .work_items_api()
        .list(
            WorkItemSearchParams::default()
                .start_date("2026-01-01")
                .created_between(1000, 2000)
                .author("root")
                .author("jane"),
        )
        .await
        .unwrap();
}

/// An id must never leave its path segment: `../admin/projects/0-5` passed as an
/// issue id has to stay an (escaped) issue id, not delete a project.
#[tokio::test]
async fn ids_cannot_escape_their_path_segment() {
    let server = MockServer::start().await;
    Mock::given(method("DELETE")).respond_with(ResponseTemplate::new(200)).mount(&server).await;
    let issues = client(&server);
    let issues = issues.issues_api();

    issues.delete("../admin/projects/0-5").await.unwrap();
    for id in ["..", ".", ""] {
        let err = issues.delete(id).await.unwrap_err();
        assert!(matches!(err, YouTrackError::InvalidPath(_)), "id {id:?}: {err:?}");
    }

    let seen = server.received_requests().await.unwrap();
    let paths: Vec<_> = seen.iter().map(|r| r.url.path().to_owned()).collect();
    assert_eq!(paths, ["/api/issues/..%2Fadmin%2Fprojects%2F0-5"]);
}

/// Issue sprints are a plain method; issue work items nest under time tracking,
/// the same way project work item types do.
#[tokio::test]
async fn issue_sprints_and_work_items_paths() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/issues/2-42/sprints"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("DELETE"))
        .and(path("/api/issues/2-42/timeTracking/workItems/9-1"))
        .respond_with(ResponseTemplate::new(200))
        .expect(1)
        .mount(&server)
        .await;

    let c = client(&server);
    let issues = c.issues_api();
    assert!(issues.sprints("2-42", ListParams::default()).await.unwrap().is_empty());
    issues.time_tracking_api("2-42").work_items_api().delete("9-1").await.unwrap();
}

fn articles_page(ids: &[&str]) -> ResponseTemplate {
    let body: Vec<_> = ids.iter().map(|id| json!({ "$type": "Article", "id": id })).collect();
    ResponseTemplate::new(200).set_body_json(body)
}

/// 5 items at page size 2: pages of 2, 2, 1, and the short page ends it
/// without a fourth request. The caller's own `top`/`skip` are overridden.
#[tokio::test]
async fn pager_streams_every_item_and_stops_on_a_short_page() {
    let server = MockServer::start().await;
    for (skip, ids) in [("0", &["1", "2"][..]), ("2", &["3", "4"]), ("4", &["5"])] {
        Mock::given(method("GET"))
            .and(path("/api/articles"))
            .and(query_param("$top", "2"))
            .and(query_param("$skip", skip))
            .and(query_param("fields", "$type,id"))
            .respond_with(articles_page(ids))
            .expect(1)
            .mount(&server)
            .await;
    }

    let c = client(&server);
    let params =
        ListParams::default().top(50).skip(7).fields(FieldsQuery::from(vec!["id".to_string()]));
    let stream = std::pin::pin!(c.articles_api().pager(params, 2).into_stream());
    let ids: Vec<String> = stream.map_ok(|a| a.id.unwrap()).try_collect().await.unwrap();
    assert_eq!(ids, ["1", "2", "3", "4", "5"]);

    // `query_param` only checks a pair is present; make sure ours are the only ones
    for req in server.received_requests().await.unwrap() {
        let keys: Vec<_> = req.url.query_pairs().map(|(k, _)| k.into_owned()).collect();
        assert_eq!(keys.iter().filter(|k| *k == "$top").count(), 1, "{}", req.url);
        assert_eq!(keys.iter().filter(|k| *k == "$skip").count(), 1, "{}", req.url);
    }
}

/// When the total is a multiple of the page size, the last page comes back
/// empty: `next_page` reports the end instead of an empty batch, and asks the
/// server nothing more after that.
#[tokio::test]
async fn pager_ends_on_an_empty_page() {
    let server = MockServer::start().await;
    for (skip, ids) in [("0", &["1", "2"][..]), ("2", &[])] {
        Mock::given(method("GET"))
            .and(path("/api/articles"))
            .and(query_param("$skip", skip))
            .respond_with(articles_page(ids))
            .expect(1)
            .mount(&server)
            .await;
    }

    let c = client(&server);
    let mut pager = c.articles_api().pager(ListParams::default(), 2);
    assert_eq!(pager.next_page().await.unwrap().map(|p| p.len()), Some(2));
    assert!(pager.next_page().await.unwrap().is_none());
    assert!(pager.next_page().await.unwrap().is_none());
}

/// Attachment urls are paths from the server root and carry the installation
/// subpath, so they must resolve against the host, not `api/`.
#[tokio::test]
async fn download_resolves_attachment_url_from_the_host_root() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/youtrack/api/files/1-1/sign=abc"))
        .and(header("authorization", "Bearer tkn"))
        .respond_with(ResponseTemplate::new(200).set_body_bytes(b"file-bytes".to_vec()))
        .expect(1)
        .mount(&server)
        .await;

    let c = YouTrackClient::new(
        reqwest::Client::new(),
        &format!("{}/youtrack", server.uri()),
        AuthorizationFlow::PermanentBearerToken("tkn".into()),
    )
    .unwrap();
    let resp = c.download("/youtrack/api/files/1-1/sign=abc").await.unwrap();
    assert_eq!(&resp.bytes().await.unwrap()[..], b"file-bytes");
}

/// The bearer token must never go to another origin, whatever url comes back.
#[tokio::test]
async fn download_refuses_other_origins() {
    let server = MockServer::start().await;
    let c = client(&server);
    let port = server.address().port();
    for url in [
        "https://evil.example/api/files/1",
        "//evil.example/api/files/1",
        &format!("https://127.0.0.1:{port}/api/files/1"), // same host, other scheme
    ] {
        let err = c.download(url).await.unwrap_err();
        assert!(matches!(err, YouTrackError::InvalidPath(_)), "{url}: {err:?}");
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn download_error_keeps_its_status() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/files/9-9"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({
            "error": "Not Found", "error_description": "no such file"
        })))
        .mount(&server)
        .await;

    let err = client(&server).download("/api/files/9-9").await.unwrap_err();
    assert_eq!(err.status(), Some(reqwest::StatusCode::NOT_FOUND));
}
