# Changelog

All notable changes to `yt-rs` are listed here. The format follows
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and the crate uses
[Semantic Versioning](https://semver.org/). While on `0.x`, a minor bump (`0.1` → `0.2`)
may break the API and a patch bump never does.

## [Unreleased]

## [0.1.2] - 2026-12-07

### Added
- `YouTrackClient::download(url)` fetches the file behind an attachment's `url` or
  `thumbnail_url` and returns the `reqwest::Response` (`bytes()`, or `chunk()` to
  stream). The URL is resolved against the host, so installations under a subpath work;
  a URL on another origin is refused before the bearer token is sent.

### Changed
- `YouTrackError::InvalidPath` also covers a download URL on another origin.

## [0.1.1] - 2026-12-07

### Added
- `pager(params, page_size)` on `issues_api()`, `articles_api()`, `users_api()` and
  `work_items_api()`: a shared `Pager` that walks `$top`/`$skip` pages, as batches
  (`next_page()`) or as a `Stream` of items (`into_stream()`).
- Direct dependency on `futures-util` (already in the tree through `reqwest`).

## [0.1.0] - 2026-12-07

### Changed (breaking)
- Renamed `YoutrackClient` → `YouTrackClient` and `YoutrackError` → `YouTrackError`
  to match the product name.
- Issue sub-resource clients now carry the `Issue` prefix, like the article and project
  ones: `IssueCommentsApi`, `IssueAttachmentsApi`, `IssueLinksApi`,
  `IssueCustomFieldsApi`, `IssueTimeTrackingApi`, `IssueVcsChangesApi`. The accessors
  (`issues_api().comments_api(id)`, …) are unchanged.
- Verbs come in pairs: `create`/`delete` make and destroy an entity, `add`/`remove`
  attach and detach an existing one. `ReactionsApi::add` is now `create`;
  `ChildArticlesApi::create` is now `add`.
- `issues_api().sprints_api(id).list(p)` is now `issues_api().sprints(id, p)`;
  `IssueSprintsApi` is removed.
- Issue work items moved to their own client, the same shape as project work item
  types: `time_tracking_api(id).work_items_api().list() / get / create / update /
  delete` replaces `list_work_items`, `get_work_item`, `create_work_item`,
  `update_work_item` and `delete_work_item`.
- `YouTrackError::ApiError(ApiError)` is now `YouTrackError::Api { status, error }`.

### Added
- `YouTrackError::status()` returns the HTTP status for every error that has one, so
  400, 403 and 404 can be told apart whatever the body looks like.

### Fixed
- 4xx responses with a YouTrack JSON body lost their HTTP status.

## [0.0.5] - 2026-12-07

### Security
- Ids are percent-encoded before they go into a request path. Before, an id such as
  `../admin/projects/0-5` passed to `issues_api().delete()` sent
  `DELETE /api/admin/projects/0-5`, and `?` or `#` in an id rewrote the query.
- Ids that are `.`, `..` or empty are refused with the new
  `YouTrackError::InvalidPath`; nothing is sent.

### Removed
- The `examples` cargo feature and the optional `tokio` dependency. Examples build from
  dev-dependencies: `cargo run -p yt-rs --example readme`.

## [0.0.4] - 2026-08-03

### Added
- Agile boards and sprints (`agiles_api()`, `sprints_api(agile_id)`).
- Global activities feed and cursor pages (`activities_api()`), saved queries, groups,
  issue link types, the instance-wide work item report (`work_items_api()`) and search
  assist (`search_api()`).
- The global tag catalogue (`tags_api()`) next to tags attached to an entity.

## [0.0.3] - 2026-08-03

### Added
- Projects admin API: custom fields, issues, time tracking settings and work item types.
- User profiles (general, notifications, time tracking), a user's saved queries and tags.
- Commands: `commands_api().apply()` / `assist()` and the `command_for` helper.
- Reactions on issue and article comments through one shared `ReactionsApi`.

## [0.0.2] - 2026-08-03

### Added
- Articles API: comments, attachments, tags and child articles.
- Shared request builders `ListParams` and `MutationParams`, multipart uploads via
  `AttachmentUpload`.

## [0.0.1] - 2026-07-21

### Added
- Models generated from YouTrack's OpenAPI description (`cargo xtask codegen`).
- `YoutrackClient` with bearer-token auth and the full Issues API: comments,
  attachments, links, custom fields, tags, time tracking, activities, project, sprints
  and VCS changes.

[Unreleased]: https://github.com/crazy-genius/yt-rs/compare/0.1.2...HEAD
[0.1.2]: https://github.com/crazy-genius/yt-rs/compare/0.1.1...0.1.2
[0.1.1]: https://github.com/crazy-genius/yt-rs/compare/0.1.0...0.1.1
[0.1.0]: https://github.com/crazy-genius/yt-rs/compare/0.0.5...0.1.0
[0.0.5]: https://github.com/crazy-genius/yt-rs/compare/0.0.4...0.0.5
[0.0.4]: https://github.com/crazy-genius/yt-rs/compare/0.0.3...0.0.4
[0.0.3]: https://github.com/crazy-genius/yt-rs/compare/0.0.2...0.0.3
[0.0.2]: https://github.com/crazy-genius/yt-rs/compare/0.0.1...0.0.2
[0.0.1]: https://github.com/crazy-genius/yt-rs/releases/tag/0.0.1
