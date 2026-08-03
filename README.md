# yt-rs

An async Rust client for the [YouTrack REST API](https://www.jetbrains.com/help/youtrack/devportal/youtrack-rest-api.html).

Models are generated from YouTrack's own OpenAPI description (`docs/openapi.json`), so the
struct and field names match the documentation you are already reading.

> **Status: 0.0.2, pre-release.** The API surface still moves between versions. Not yet
> published to crates.io.

## Install

```toml
[dependencies]
yt-rs = { git = "https://github.com/crazy-genius/yt-rs" }
reqwest = { version = "0.13", features = ["rustls", "json", "multipart"] }
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

You bring your own `reqwest::Client` — connection pooling, proxies, timeouts and TLS stay
under your control.

## Quick start

```rust
use yt_rs::{AuthorizationFlow, FieldsQuery, IssueSearchParams, YoutrackClient};

#[tokio::main]
async fn main() -> yt_rs::Result<()> {
    let client = YoutrackClient::new(
        reqwest::Client::new(),
        "https://youtrack.example.com",           // host only, `api/` is appended for you
        AuthorizationFlow::PermanentBearerToken(std::env::var("YOUTRACK_TOKEN").unwrap()),
    )?;

    let issues = client
        .issues_api()
        .list(
            IssueSearchParams::default()
                .query("for: me #Unresolved")
                .top(10)
                .fields(FieldsQuery::from(vec!["id".into(), "summary".into()])),
        )
        .await?;

    for issue in &issues {
        println!("{:?} — {:?}", issue.id, issue.summary);
    }
    Ok(())
}
```

Installations served from a subpath work too: pass `https://example.com/youtrack` and
requests go to `https://example.com/youtrack/api/…`.

## Concepts

### Resource clients

`YoutrackClient` is a cheap handle. Each resource gets its own borrowed client, and
sub-resources are reached by passing the parent id:

```rust
client.users_api()                                  // /users
client.issues_api()                                 // /issues
client.issues_api().comments_api("2-42")            // /issues/2-42/comments
client.issues_api().comments_api("2-42").reactions_api("4-7")
client.articles_api()                               // /articles
client.articles_api().attachments_api("42-1")       // /articles/42-1/attachments
client.projects_api()                               // /admin/projects
client.commands_api()                               // /commands
```

Method names are uniform across every resource: `list`, `get`, `create`, `update`,
`delete`. Where YouTrack's own wording differs the name follows YouTrack — attaching an
existing tag is `add`/`remove`, not `create`/`delete`.

### Field selection

YouTrack returns nothing but `id` and `$type` unless you ask for fields. `FieldsQuery`
carries that list and **always injects `$type`**, because the generated models dispatch
polymorphic types on it:

```rust
let fields = FieldsQuery::from(vec!["id".into(), "summary".into(), "reporter(login)".into()]);
let issue = client.issues_api().get("2-42", Some(fields)).await?;
```

Nested selections (`reporter(login,fullName)`) are passed through verbatim.

### Request parameters

Paging and mutation flags are builders, shared by every resource:

```rust
use yt_rs::{ListParams, MutationParams};

ListParams::default().top(50).skip(100).fields(fields);        // $top, $skip, fields
MutationParams::default().mute(true).draft_id("42-0").fields(fields);
```

`mute(true)` maps to `muteUpdateNotifications` — use it for bulk edits so watchers are not
flooded.

### Unknown types degrade instead of failing

Polymorphic responses from a newer YouTrack than this crate knows about deserialize into
an `Unknown(serde_json::Value)` variant rather than failing the whole parse. Accessors for
shared fields work across variants and return `None` for `Unknown`:

```rust
let me = client.users_api().me(Some(fields)).await?;
println!("{:?}", me.login());   // Option<&str>
```

### Errors

Every call returns `yt_rs::Result<T>` = `Result<T, YoutrackError>`:

| Variant | When |
| --- | --- |
| `ApiError` | 4xx with a YouTrack error body (`error`, `error_description`) |
| `UnexpectedStatus { status, body }` | 5xx, or a 4xx body that isn't YouTrack JSON (proxy HTML) |
| `Reqwest` | connection, TLS, timeout |
| `Decode` | response JSON did not match the model |
| `Uri` | the host string failed to parse |

## More examples

Create an article and attach a file:

```rust
use yt_rs::{Article, AttachmentUpload, MutationParams};

let article = client
    .articles_api()
    .create(
        &Article {
            summary: Some("Runbook: on-call".into()),
            content: Some("## Paging\n…".into()),
            project: Some(Box::new(project)),
            ..Default::default()
        },
        MutationParams::default(),
    )
    .await?;

let id = article.id.as_deref().unwrap();
client
    .articles_api()
    .attachments_api(id)
    .create(
        vec![AttachmentUpload { file_name: "diagram.png".into(), bytes: png }],
        MutationParams::default(),
    )
    .await?;
```

Apply a YouTrack command to several issues at once:

```rust
use yt_rs::CommandListRequest;

client
    .commands_api()
    .apply(
        &CommandListRequest::new("State Fixed", vec!["DEMO-1".into(), "DEMO-2".into()])
            .comment("released in 1.4.0"),
    )
    .await?;
```

### Runnable examples

```bash
export YOUTRACK_HOST=https://youtrack.example.com
export YOUTRACK_TOKEN=perm:…

cargo run -p yt-rs --features examples --example readme
cargo run -p yt-rs --features examples --example list-issues
cargo run -p yt-rs --features examples --example read-issue
```

## API coverage

Counts are HTTP operations in `docs/openapi.json`.

### Implemented

- [x] **Issues** — `/issues` (48/48)
  - [x] CRUD, `list` with YouTrack query language, `issuesGetter/count`
  - [x] Comments and comment reactions
  - [x] Attachments (multipart upload)
  - [x] Links, custom fields, tags
  - [x] Time tracking and work items
  - [x] Activities and activity cursor pages
  - [x] Project, sprints, VCS changes
- [x] **Articles** — `/articles` (29/29)
  - [x] CRUD, parent article, child articles
  - [x] Comments and comment reactions
  - [x] Attachments (multipart upload)
  - [x] Tags
- [x] **Commands** — `/commands` (1/2)
  - [x] `POST /commands`
  - [ ] `POST /commands/assist`

### Partial

- [ ] **Users** — `/users` (1/11)
  - [x] `users/me`
  - [ ] User lookup and list
  - [ ] Profiles: general, notifications, time tracking
  - [ ] Per-user saved queries and tags
- [ ] **Projects** — `/admin/projects` (1/22)
  - [x] `list`
  - [ ] Project CRUD
  - [ ] Per-project custom fields
  - [ ] Per-project issues, articles, time-tracking settings

### Not started

- [ ] **Admin: custom field settings** — `/admin/customFieldSettings` (73)
- [ ] **Admin: global settings** — `/admin/globalSettings` (14)
- [ ] **Admin: time-tracking settings** — `/admin/timeTrackingSettings` (8)
- [ ] **Admin: database backup** — `/admin/databaseBackup` (5)
- [ ] **Admin: telemetry** — `/admin/telemetry` (1)
- [ ] **Agile boards and sprints** — `/agiles` (10)
- [ ] **Tags (global)** — `/tags` (6)
- [ ] **Issue link types** — `/issueLinkTypes` (5)
- [ ] **Saved queries** — `/savedQueries` (5)
- [ ] **Activities (global)** — `/activities`, `/activitiesPage` (3)
- [ ] **Groups** — `/groups` (2)
- [ ] **Work items (global)** — `/workItems` (2)
- [ ] **Search assist** — `/search/assist` (1)

### Beyond the endpoint list

- [ ] OAuth 2.0 — only permanent tokens are supported today
- [ ] Automatic paging — call `list` with `ListParams::top`/`skip` yourself
- [ ] Rate-limit handling and retries — configure them on your `reqwest::Client`

## Development

```bash
make lint      # rustfmt --check, clippy -D warnings, and a codegen freshness check
cargo test     # unit tests, model round-trips, and wiremock HTTP tests
```

Model structs under `crates/yt-rs/src/models/generated/` are produced by the `generator`
crate from `docs/openapi.json` — edit the generator, not its output:

```bash
cargo xtask codegen
```

## License

Apache-2.0. See [LICENSE_APACHE](LICENSE_APACHE).
