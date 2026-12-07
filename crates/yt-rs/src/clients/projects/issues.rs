use crate::YoutrackClient;
use crate::clients::esc;
use crate::clients::params::{IssueListParams, MutationParams};
use crate::constants::ENDPOINT_ADMIN_PROJECTS;
use crate::models::{FieldsQuery, Issue};

pub struct ProjectIssuesApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
    pub(crate) project_id: &'a str,
}
impl<'a> ProjectIssuesApi<'a> {
    pub(super) fn base(&self) -> String {
        format!("{}/{}/issues", ENDPOINT_ADMIN_PROJECTS, esc(self.project_id))
    }

    pub async fn list(&self, params: IssueListParams) -> crate::Result<Vec<Issue>> {
        let query = params.into_query();
        self.internal.get(self.base().as_str(), Some(&query)).await
    }

    pub async fn get(&self, issue_id: &str, fields: Option<FieldsQuery>) -> crate::Result<Issue> {
        self.internal
            .get(
                format!("{}/{issue_id}", self.base(), issue_id = esc(issue_id)).as_str(),
                fields.as_ref(),
            )
            .await
    }

    pub async fn create(&self, issue: &Issue, params: MutationParams) -> crate::Result<Issue> {
        let query = params.into_query();
        self.internal.post(self.base().as_str(), Some(&query), issue).await
    }

    pub async fn update(
        &self,
        issue_id: &str,
        issue: &Issue,
        params: MutationParams,
    ) -> crate::Result<Issue> {
        let query = params.into_query();
        self.internal
            .post(
                format!("{}/{issue_id}", self.base(), issue_id = esc(issue_id)).as_str(),
                Some(&query),
                issue,
            )
            .await
    }

    pub async fn delete(&self, issue_id: &str) -> crate::Result<()> {
        self.internal
            .delete(format!("{}/{issue_id}", self.base(), issue_id = esc(issue_id)).as_str())
            .await
    }
}
