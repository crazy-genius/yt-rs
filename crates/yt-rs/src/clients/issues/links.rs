use crate::clients::esc;
use crate::clients::params::{ListParams, MutationParams};
use crate::constants::ENDPOINT_ISSUES;
use crate::{FieldsQuery, Issue, IssueLink, YoutrackClient};

pub struct LinksApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
    pub(crate) issue_id: &'a str,
}
impl<'a> LinksApi<'a> {
    fn base(&self) -> String {
        format!("{}/{}/links", ENDPOINT_ISSUES, esc(self.issue_id))
    }

    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<IssueLink>> {
        let query = params.into_query();
        self.internal.get(self.base().as_str(), Some(&query)).await
    }

    pub async fn get(
        &self,
        link_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<IssueLink> {
        self.internal
            .get(
                format!("{}/{link_id}", self.base(), link_id = esc(link_id)).as_str(),
                fields.as_ref(),
            )
            .await
    }

    pub async fn list_issues(
        &self,
        link_id: &str,
        params: ListParams,
    ) -> crate::Result<Vec<Issue>> {
        let query = params.into_query();
        self.internal
            .get(
                format!("{}/{link_id}/issues", self.base(), link_id = esc(link_id)).as_str(),
                Some(&query),
            )
            .await
    }

    pub async fn add_issue(
        &self,
        link_id: &str,
        issue: &Issue,
        params: MutationParams,
    ) -> crate::Result<Issue> {
        let query = params.into_query();
        self.internal
            .post(
                format!("{}/{link_id}/issues", self.base(), link_id = esc(link_id)).as_str(),
                Some(&query),
                issue,
            )
            .await
    }

    pub async fn remove_issue(&self, link_id: &str, issue_id: &str) -> crate::Result<()> {
        self.internal
            .delete(
                format!(
                    "{}/{link_id}/issues/{issue_id}",
                    self.base(),
                    link_id = esc(link_id),
                    issue_id = esc(issue_id)
                )
                .as_str(),
            )
            .await
    }
}
