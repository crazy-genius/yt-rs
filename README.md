# yt-rs

An async Rust client for the [YouTrack REST API](https://www.jetbrains.com/help/youtrack/devportal/youtrack-rest-api.html).

Models are generated from YouTrack's own OpenAPI description (`docs/openapi.json`), so the
struct and field names match the documentation you are already reading.

> **Status: pre-release (0.x).** The API may still change between minor versions — see
> [CHANGELOG.md](CHANGELOG.md). Not yet published to crates.io.

## Install

```toml
[dependencies]
yt-rs = { git = "https://github.com/crazy-genius/yt-rs", tag = "0.1.2" }
reqwest = { version = "0.13", features = ["rustls", "json", "multipart"] }
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
```

You bring your own `reqwest::Client` — connection pooling, proxies, timeouts and TLS stay
under your control.

## Quick start

```rust
use yt_rs::{AuthorizationFlow, FieldsQuery, IssueSearchParams, YouTrackClient};

#[tokio::main]
async fn main() -> yt_rs::Result<()> {
    let client = YouTrackClient::new(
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

`YouTrackClient` is a cheap handle. Each resource gets its own borrowed client, and
sub-resources are reached by passing the parent id:

```rust
client.users_api()                                  // /users
client.users_api().profiles_api("1-1")              // /users/1-1/profiles/*
client.issues_api()                                 // /issues
client.issues_api().comments_api("2-42")            // /issues/2-42/comments
client.issues_api().comments_api("2-42").reactions_api("4-7")
client.issues_api().time_tracking_api("2-42").work_items_api()
client.articles_api()                               // /articles
client.articles_api().attachments_api("42-1")       // /articles/42-1/attachments
client.projects_api()                               // /admin/projects
client.projects_api().custom_fields_api("0-5")      // /admin/projects/0-5/customFields
client.projects_api().time_tracking_api("0-5").work_item_types_api()
client.agiles_api().sprints_api("98-1")             // /agiles/98-1/sprints
client.tags_api()                                   // /tags — the catalogue
client.issues_api().tags_api("2-42")                // tags *on* one issue
client.commands_api()                               // /commands
client.activities_api()                             // /activities, /activitiesPage
client.work_items_api()                             // /workItems
client.saved_queries_api()                          // /savedQueries
client.issue_link_types_api()                       // /issueLinkTypes
client.groups_api()                                 // /groups
client.search_api()                                 // /search/assist
```

Method names are uniform across every resource: `list`, `get`, `create`, `update`,
`delete`. Verbs come in pairs: `create`/`delete` make and destroy an entity, while
`add`/`remove` attach and detach an existing one — a tag on an issue, a child article,
a custom field on a project.

Two pairs look similar and are not. `tags_api()` on the client is the tag catalogue
(`TagsApi`: create, rename, delete a tag); `tags_api(id)` on an issue or article attaches
and detaches existing ones (`AttachedTagsApi`). Likewise `activities_api()` is the
instance-wide feed, while `issues_api().activities_api(id)` is one issue's history.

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
use yt_rs::{IssueListParams, ListParams, MutationParams};

ListParams::default().top(50).skip(100).fields(fields);        // $top, $skip, fields
MutationParams::default().mute(true).draft_id("42-0").fields(fields);
IssueListParams::default().custom_field("Priority").top(50);   // issues under a parent
```

`mute(true)` maps to `muteUpdateNotifications` — use it for bulk edits so watchers are not
flooded.

Endpoints with filters of their own get their own builder: `IssueSearchParams` for
`/issues` (YouTrack query language), `ActivityParams`/`ActivityPageParams` for activity
feeds, `WorkItemSearchParams` for the `/workItems` report.

### Paging

`pager(params, page_size)` walks a list for you — on issues, articles, users and the
work item report. Take it item by item as a `Stream` (add `futures-util` to your
dependencies for `TryStreamExt`), or batch by batch:

```rust
use futures_util::TryStreamExt;

let params = IssueSearchParams::default().query("#Unresolved sort by: created asc");
let mut issues = std::pin::pin!(client.issues_api().pager(params, 100).into_stream());
while let Some(issue) = issues.try_next().await? {
    println!("{:?}", issue.id_readable);
}

let mut pages = client.users_api().pager(ListParams::default(), 200);
while let Some(batch) = pages.next_page().await? { /* Vec<User> */ }
```

The pager sets `$top`/`$skip` itself and ignores any you put in `params`. YouTrack pages
by offset, so an issue that moves while you page can repeat or be skipped — sort by
something that does not change, as above.

### Unknown types degrade instead of failing

Polymorphic responses from a newer YouTrack than this crate knows about deserialize into
an `Unknown(serde_json::Value)` variant rather than failing the whole parse. Accessors for
shared fields work across variants and return `None` for `Unknown`:

```rust
let me = client.users_api().me(Some(fields)).await?;
println!("{:?}", me.login());   // Option<&str>
```

### Errors

Every call returns `yt_rs::Result<T>` = `Result<T, YouTrackError>`:

| Variant | When |
| --- | --- |
| `Api { status, error }` | 4xx with a YouTrack error body (`error`, `error_description`) |
| `UnexpectedStatus { status, body }` | 5xx, or a 4xx body that isn't YouTrack JSON (proxy HTML) |
| `Reqwest` | connection, TLS, timeout |
| `Decode` | response JSON did not match the model |
| `Uri` | the host string failed to parse |
| `InvalidPath` | an id was `.`, `..` or empty, or a download URL is on another host; nothing was sent |

`err.status()` gives the HTTP status for any variant that has one, so telling a
403 from a 404 does not depend on the body shape:

```rust
match client.issues_api().get("DEMO-1", None).await {
    Err(e) if e.status() == Some(reqwest::StatusCode::NOT_FOUND) => { /* missing */ }
    Err(e) if e.status() == Some(reqwest::StatusCode::FORBIDDEN) => { /* no access */ }
    other => { other?; }
}
```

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

Download an attachment. `download` takes the `url` (or `thumbnail_url`) YouTrack returns,
resolves it against your host and hands back the `reqwest::Response`:

```rust
let fields = FieldsQuery::from(vec!["name".into(), "url".into()]);
for att in client.issues_api().attachments_api("2-42").list(ListParams::default().fields(fields)).await? {
    let mut resp = client.download(att.url.as_deref().unwrap_or_default()).await?;
    let mut file = std::fs::File::create(att.name.as_deref().unwrap_or("attachment"))?;
    while let Some(chunk) = resp.chunk().await? {   // streams; `bytes()` reads it all
        std::io::Write::write_all(&mut file, &chunk)?;
    }
}
```

The bearer token goes along, so a URL on another scheme, host or port is refused.

Apply a YouTrack command to several issues at once:

```rust
use yt_rs::{MutationParams, command_for};

let mut cmd = command_for("State Fixed", vec!["DEMO-1".into(), "DEMO-2".into()]);
cmd.comment = Some("released in 1.4.0".into());

client.commands_api().apply(&cmd, MutationParams::default().mute(true)).await?;
```

`command_for` fills in the common fields of the generated `CommandList` model; set
`comment`, `silent` or `run_as` on it directly for the rest. `commands_api().assist(…)`
takes the same value and returns it with `commands` parsed and `suggestions` filled — that
is the endpoint behind YouTrack's own command autocomplete.

### Runnable examples

```bash
export YOUTRACK_HOST=https://youtrack.example.com
export YOUTRACK_TOKEN=perm:…

cargo run -p yt-rs --example readme
cargo run -p yt-rs --example list-issues
cargo run -p yt-rs --example read-issue
```

## API coverage

Counts are HTTP operations in `docs/openapi.json`.

### Implemented

- [x] **Issues** — `/issues` (48/48)
  - [x] CRUD, `list` with YouTrack query language, `issuesGetter/count`
  - [x] Comments and comment reactions
  - [x] Attachments (multipart upload, `download`)
  - [x] Links, custom fields, tags
  - [x] Time tracking and work items
  - [x] Activities and activity cursor pages
  - [x] Project, sprints, VCS changes
- [x] **Articles** — `/articles` (29/29)
  - [x] CRUD, parent article, child articles
  - [x] Comments and comment reactions
  - [x] Attachments (multipart upload, `download`)
  - [x] Tags
- [x] **Projects** — `/admin/projects` (22/22)
  - [x] CRUD and `list`, with the `template` parameter on create
  - [x] Per-project custom fields
  - [x] Per-project issues and articles
  - [x] Time-tracking settings and work item types
- [x] **Users** — `/users` (11/11)
  - [x] `users/me`, lookup and list
  - [x] Profiles: general, notifications, time tracking
  - [x] Per-user saved queries and tags
- [x] **Agile boards** — `/agiles` (10/10)
  - [x] Board CRUD, with the `template` parameter on create
  - [x] Sprints per board
- [x] **Tags** — `/tags` (6/6)
  - [x] Catalogue CRUD, filtered by name
  - [x] The issues carrying a tag
- [x] **Issue link types** — `/issueLinkTypes` (5/5)
- [x] **Saved queries** — `/savedQueries` (5/5)
- [x] **Activities, instance-wide** — `/activities`, `/activitiesPage` (3/3)
- [x] **Commands** — `/commands` (2/2)
  - [x] Apply a command to a set of issues
  - [x] `commands/assist` — parse and autocomplete a command
- [x] **Groups** — `/groups` (2/2), read-only, as YouTrack defines it
- [x] **Work items, instance-wide** — `/workItems` (2/2), read-only reporting
- [x] **Search assist** — `/search/assist` (1/1)

That is **147 of 147** operations outside `/admin`.

### Not started

Everything under `/admin` except projects — 101 operations, dominated by one group:

- [ ] **Custom field settings** — `/admin/customFieldSettings` (73)
- [ ] **Global settings** — `/admin/globalSettings` (14)
- [ ] **Time-tracking settings** — `/admin/timeTrackingSettings` (8)
- [ ] **Database backup** — `/admin/databaseBackup` (5)
- [ ] **Telemetry** — `/admin/telemetry` (1)

### Beyond the endpoint list

- [ ] OAuth 2.0 — only permanent tokens are supported today
- [x] Automatic paging — `pager()` on issues, articles, users and work items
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
