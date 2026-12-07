// relative and with a trailing slash: joined onto the host url in
// `YouTrackClient::new`, and endpoint paths are joined onto the result
pub const REST_API_PREFIX: &str = "api/";

pub const ENDPOINT_USERS: &str = "users";
pub const ENDPOINT_ISSUES: &str = "issues";
pub const ENDPOINT_ISSUES_COUNT: &str = "issuesGetter/count";

pub const ENDPOINT_ARTICLES: &str = "articles";
pub const ENDPOINT_COMMANDS: &str = "commands";
pub const ENDPOINT_ADMIN_PROJECTS: &str = "admin/projects";

pub const ENDPOINT_AGILES: &str = "agiles";
pub const ENDPOINT_TAGS: &str = "tags";
pub const ENDPOINT_GROUPS: &str = "groups";
pub const ENDPOINT_SAVED_QUERIES: &str = "savedQueries";
pub const ENDPOINT_ISSUE_LINK_TYPES: &str = "issueLinkTypes";
pub const ENDPOINT_WORK_ITEMS: &str = "workItems";
pub const ENDPOINT_ACTIVITIES: &str = "activities";
pub const ENDPOINT_ACTIVITIES_PAGE: &str = "activitiesPage";
pub const ENDPOINT_SEARCH_ASSIST: &str = "search/assist";
