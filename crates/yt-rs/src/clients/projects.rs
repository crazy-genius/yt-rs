use crate::clients::esc;
mod custom_fields;
pub use custom_fields::*;
mod issues;
pub use issues::*;
mod time_tracking;
pub use time_tracking::*;

use crate::YouTrackClient;
use crate::clients::params::{ListParams, fields_query};
use crate::constants::ENDPOINT_ADMIN_PROJECTS;
use crate::models::{Article, FieldsQuery, Project};

pub struct ProjectsApi<'a> {
    pub(crate) client: &'a YouTrackClient,
}

impl<'a> ProjectsApi<'a> {
    pub fn custom_fields_api(&self, project_id: &'a str) -> ProjectCustomFieldsApi<'a> {
        ProjectCustomFieldsApi { client: self.client, project_id }
    }

    pub fn issues_api(&self, project_id: &'a str) -> ProjectIssuesApi<'a> {
        ProjectIssuesApi { client: self.client, project_id }
    }

    pub fn time_tracking_api(&self, project_id: &'a str) -> ProjectTimeTrackingApi<'a> {
        ProjectTimeTrackingApi { client: self.client, project_id }
    }

    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<Project>> {
        let query = params.into_query();
        self.client.get(ENDPOINT_ADMIN_PROJECTS, Some(&query)).await
    }

    /// `template` is a YouTrack project template id (`kanban`, `scrum`, …);
    /// `None` creates a project with no preset boards or fields.
    pub async fn create(
        &self,
        project: &Project,
        template: Option<&str>,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<Project> {
        let mut query = fields_query(fields);
        if let Some(template) = template {
            query.push(("template", template.to_owned()));
        }
        self.client.post(ENDPOINT_ADMIN_PROJECTS, Some(&query), project).await
    }

    pub async fn get(
        &self,
        project_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<Project> {
        self.client
            .get(
                format!("{ENDPOINT_ADMIN_PROJECTS}/{project_id}", project_id = esc(project_id))
                    .as_str(),
                fields.as_ref(),
            )
            .await
    }

    pub async fn update(
        &self,
        project_id: &str,
        project: &Project,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<Project> {
        self.client
            .post(
                format!("{ENDPOINT_ADMIN_PROJECTS}/{project_id}", project_id = esc(project_id))
                    .as_str(),
                fields.as_ref(),
                project,
            )
            .await
    }

    pub async fn delete(&self, project_id: &str) -> crate::Result<()> {
        self.client
            .delete(
                format!("{ENDPOINT_ADMIN_PROJECTS}/{project_id}", project_id = esc(project_id))
                    .as_str(),
            )
            .await
    }

    pub async fn articles(
        &self,
        project_id: &str,
        params: ListParams,
    ) -> crate::Result<Vec<Article>> {
        let query = params.into_query();
        self.client
            .get(
                format!(
                    "{ENDPOINT_ADMIN_PROJECTS}/{project_id}/articles",
                    project_id = esc(project_id)
                )
                .as_str(),
                Some(&query),
            )
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{AuthorizationFlow, YouTrackClient};
    use reqwest::Client;

    #[test]
    fn admin_projects_endpoint_joins_under_api_prefix() {
        let client = YouTrackClient::new(
            Client::new(),
            "https://yt.example.com",
            AuthorizationFlow::PermanentBearerToken(String::new()),
        )
        .unwrap();
        let endpoint = client.base_uri.join(ENDPOINT_ADMIN_PROJECTS).unwrap();
        assert_eq!(endpoint.as_str(), "https://yt.example.com/api/admin/projects");
    }
}
