use crate::ListParams;
use crate::YoutrackClient;
use crate::constants::ENDPOINT_ADMIN_PROJECTS;
use crate::models::Project;
use reqwest::Method;

pub struct ProjectsApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
}

impl<'a> ProjectsApi<'a> {
    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<Project>> {
        let query = params.into_query();
        self.internal
            .inner_send_with_serde::<_, (), Vec<Project>>(
                ENDPOINT_ADMIN_PROJECTS,
                Method::GET,
                Some(&query),
                None,
            )
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AuthorizationFlow, YoutrackClient};
    use reqwest::Client;

    #[test]
    fn admin_projects_endpoint_joins_under_api_prefix() {
        let client = YoutrackClient::new(
            Client::new(),
            "https://yt.example.com",
            AuthorizationFlow::PermanentBearerToken(String::new()),
        )
        .unwrap();
        let endpoint = client.base_uri.join(ENDPOINT_ADMIN_PROJECTS).unwrap();
        assert_eq!(endpoint.as_str(), "https://yt.example.com/api/admin/projects");
    }
}
