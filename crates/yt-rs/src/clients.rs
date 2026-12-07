use crate::YoutrackError;
pub use crate::clients::activities::*;
pub use crate::clients::agiles::*;
pub use crate::clients::articles::*;
pub use crate::clients::commands::*;
pub use crate::clients::groups::*;
pub use crate::clients::issue_link_types::*;
pub use crate::clients::issues::*;
pub use crate::clients::params::*;
pub use crate::clients::projects::*;
pub use crate::clients::reactions::*;
pub use crate::clients::saved_queries::*;
pub use crate::clients::search::*;
pub use crate::clients::tags::*;
pub use crate::clients::users::*;
pub use crate::clients::work_items::*;
use crate::constants::REST_API_PREFIX;
use crate::models::ApiError;
use reqwest::{Client, Method, RequestBuilder, Response, Url};
use serde::Serialize;
use serde::de::DeserializeOwned;

mod activities;
mod agiles;
mod articles;
mod commands;
mod groups;
mod issue_link_types;
mod issues;
mod params;
mod projects;
mod reactions;
mod saved_queries;
mod search;
mod tags;
mod users;
mod work_items;

/// Percent-encodes an id so it stays a single path segment. Everything but
/// RFC 3986 unreserved characters is encoded, `%` included, so `%2F` stays literal.
pub(crate) fn esc(id: &str) -> String {
    use std::fmt::Write as _;
    let mut out = String::with_capacity(id.len());
    for b in id.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            let _ = write!(out, "%{b:02X}");
        }
    }
    out
}

#[derive(Clone)]
pub enum AuthorizationFlow {
    PermanentBearerToken(String),
}

#[derive(Clone)]
pub struct YoutrackClient {
    pub(crate) http: Client,
    pub(crate) base_uri: Url,
    authorization_flow: AuthorizationFlow,
}
impl YoutrackClient {
    /// `host_uri` is the YouTrack host only, e.g. `https://youtrack.example.com`
    /// or `https://example.com/youtrack` for installations under a subpath.
    /// The `api/` prefix is appended internally.
    pub fn new(http: Client, host_uri: &str, auth_flow: AuthorizationFlow) -> crate::Result<Self> {
        let mut base_uri: Url = host_uri.parse()?;
        // Url::join treats the last segment of a slash-less path as a file
        // name and would replace it, so make the path explicitly a directory
        if !base_uri.path().ends_with('/') {
            let path = format!("{}/", base_uri.path());
            base_uri.set_path(&path);
        }
        let base_uri = base_uri.join(REST_API_PREFIX)?;

        Ok(Self { http, base_uri, authorization_flow: auth_flow })
    }

    pub(crate) async fn get<Q, R>(&self, path: &str, query: Option<&Q>) -> crate::Result<R>
    where
        Q: Serialize + ?Sized,
        R: DeserializeOwned,
    {
        self.send::<Q, (), R>(path, Method::GET, query, None).await
    }

    pub(crate) async fn post<Q, B, R>(
        &self,
        path: &str,
        query: Option<&Q>,
        body: &B,
    ) -> crate::Result<R>
    where
        Q: Serialize + ?Sized,
        B: Serialize + ?Sized,
        R: DeserializeOwned,
    {
        self.send(path, Method::POST, query, Some(body)).await
    }

    /// YouTrack answers every `DELETE` with `200 OK` and an empty body.
    pub(crate) async fn delete(&self, path: &str) -> crate::Result<()> {
        self.send::<(), (), ()>(path, Method::DELETE, None, None).await
    }

    async fn send<Q, B, R>(
        &self,
        path: &str,
        method: Method,
        query: Option<&Q>,
        payload: Option<&B>,
    ) -> crate::Result<R>
    where
        Q: Serialize + ?Sized,
        B: Serialize + ?Sized,
        R: DeserializeOwned,
    {
        let endpoint = self.endpoint(path)?;
        let mut request_builder = self.http.request(method, endpoint);

        if let Some(query) = query {
            request_builder = request_builder.query(query);
        }
        if let Some(payload) = payload {
            request_builder = request_builder.json(payload);
        }

        let response = self.inner_send_authorized(request_builder).await?;
        self.decode_response(response).await
    }

    pub(crate) async fn inner_send_multipart<R>(
        &self,
        path: &str,
        query: &[(&str, String)],
        form: reqwest::multipart::Form,
    ) -> crate::Result<R>
    where
        R: DeserializeOwned,
    {
        let endpoint = self.endpoint(path)?;
        let request_builder =
            self.http.request(Method::POST, endpoint).query(query).multipart(form);

        let response = self.inner_send_authorized(request_builder).await?;
        self.decode_response(response).await
    }

    /// Ids are already escaped by [`esc`], so they cannot add `/`, `?` or `#`.
    /// `Url::join` still resolves `.`/`..` (also as `%2e`), and an empty id
    /// would hit the parent collection, so those segments are refused here.
    fn endpoint(&self, path: &str) -> crate::Result<Url> {
        if path.split('/').any(|s| s.is_empty() || s == "." || s == "..") {
            return Err(YoutrackError::InvalidPath(path.to_owned()));
        }
        Ok(self.base_uri.join(path)?)
    }

    async fn decode_response<R>(&self, response: Response) -> crate::Result<R>
    where
        R: DeserializeOwned,
    {
        let status = response.status();
        let bytes = response.bytes().await?;

        if status.is_success() {
            // empty bodies (204 No Content, DELETE responses) deserialize
            // as `null`, so `R = ()` and `R = Option<T>` keep working
            let data = if bytes.is_empty() {
                serde_json::from_slice(b"null")?
            } else {
                serde_json::from_slice(&bytes)?
            };
            return Ok(data);
        }

        if status.is_client_error()
            && let Ok(err) = serde_json::from_slice::<ApiError>(&bytes)
        {
            return Err(YoutrackError::ApiError(err));
        }

        // server errors and client errors whose body is not a youtrack
        // ApiError json (e.g. html from a reverse proxy)
        Err(YoutrackError::UnexpectedStatus {
            status,
            body: String::from_utf8_lossy(&bytes).into_owned(),
        })
    }

    pub(crate) async fn inner_send_authorized(
        &self,
        req: RequestBuilder,
    ) -> reqwest::Result<Response> {
        let req = match &self.authorization_flow {
            AuthorizationFlow::PermanentBearerToken(token) => req.bearer_auth(token),
        };

        let request = req.build()?;
        self.http.execute(request).await
    }
}
impl YoutrackClient {
    pub fn users_api(&self) -> UsersApi<'_> {
        UsersApi { internal: self }
    }

    pub fn issues_api(&self) -> IssuesApi<'_> {
        IssuesApi { internal: self }
    }

    pub fn commands_api(&self) -> CommandsApi<'_> {
        CommandsApi { internal: self }
    }

    pub fn projects_api(&self) -> ProjectsApi<'_> {
        ProjectsApi { internal: self }
    }

    pub fn articles_api(&self) -> ArticlesApi<'_> {
        ArticlesApi { internal: self }
    }

    pub fn agiles_api(&self) -> AgilesApi<'_> {
        AgilesApi { internal: self }
    }

    pub fn tags_api(&self) -> TagsApi<'_> {
        TagsApi { internal: self }
    }

    pub fn groups_api(&self) -> GroupsApi<'_> {
        GroupsApi { internal: self }
    }

    pub fn saved_queries_api(&self) -> SavedQueriesApi<'_> {
        SavedQueriesApi { internal: self }
    }

    pub fn issue_link_types_api(&self) -> IssueLinkTypesApi<'_> {
        IssueLinkTypesApi { internal: self }
    }

    pub fn work_items_api(&self) -> WorkItemsApi<'_> {
        WorkItemsApi { internal: self }
    }

    pub fn activities_api(&self) -> ActivitiesApi<'_> {
        ActivitiesApi { internal: self }
    }

    pub fn search_api(&self) -> SearchApi<'_> {
        SearchApi { internal: self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn client(host: &str) -> YoutrackClient {
        YoutrackClient::new(
            Client::new(),
            host,
            AuthorizationFlow::PermanentBearerToken(String::new()),
        )
        .unwrap()
    }

    #[test]
    fn base_uri_appends_api_prefix() {
        for (host, expected) in [
            ("https://yt.example.com", "https://yt.example.com/api/"),
            ("https://yt.example.com/", "https://yt.example.com/api/"),
            ("https://example.com/youtrack", "https://example.com/youtrack/api/"),
            ("https://example.com/youtrack/", "https://example.com/youtrack/api/"),
        ] {
            assert_eq!(client(host).base_uri.as_str(), expected, "host: {host}");
        }
    }

    #[test]
    fn esc_keeps_ids_in_one_segment() {
        assert_eq!(esc("DEMO-1"), "DEMO-1");
        assert_eq!(esc("../admin/projects/0-5"), "..%2Fadmin%2Fprojects%2F0-5");
        assert_eq!(esc("a?b#c%2e d"), "a%3Fb%23c%252e%20d");
    }

    #[test]
    fn endpoint_refuses_dot_and_empty_segments() {
        let c = client("https://yt.example.com");
        for id in ["..", ".", ""] {
            let path = format!("issues/{}", esc(id));
            assert!(matches!(c.endpoint(&path), Err(YoutrackError::InvalidPath(_))), "id {id:?}");
        }
        let ok = c.endpoint(&format!("issues/{}", esc("../admin/projects/0-5"))).unwrap();
        assert_eq!(ok.as_str(), "https://yt.example.com/api/issues/..%2Fadmin%2Fprojects%2F0-5");
    }

    #[test]
    fn endpoint_paths_join_under_api_prefix() {
        let endpoint = client("https://yt.example.com").base_uri.join("users/me").unwrap();
        assert_eq!(endpoint.as_str(), "https://yt.example.com/api/users/me");
    }
}
