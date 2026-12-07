use crate::clients::esc;
mod comments;
pub use comments::*;
mod attachments;
pub use attachments::*;
mod links;
pub use links::*;
mod custom_fields;
pub use custom_fields::*;
mod time_tracking;
pub use time_tracking::*;
mod activities;
pub use activities::*;
mod project;
pub use project::*;
mod vcs_changes;
pub use vcs_changes::*;

use crate::clients::params::{IssueSearchParams, ListParams, MutationParams, fields_query};
use crate::constants::{ENDPOINT_ISSUES, ENDPOINT_ISSUES_COUNT};
use crate::{
    AttachedTagsApi, FieldsQuery, Issue, IssueCountResponse, Pager, Sprint, YouTrackClient,
};

pub struct IssuesApi<'a> {
    pub(crate) client: &'a YouTrackClient,
}
impl<'a> IssuesApi<'a> {
    pub fn activities_api(&self, issue_id: &'a str) -> IssueActivitiesApi<'a> {
        IssueActivitiesApi { client: self.client, issue_id }
    }

    pub fn comments_api(&self, issue_id: &'a str) -> IssueCommentsApi<'a> {
        IssueCommentsApi { client: self.client, issue_id }
    }

    pub fn attachments_api(&self, issue_id: &'a str) -> IssueAttachmentsApi<'a> {
        IssueAttachmentsApi { client: self.client, issue_id }
    }

    pub fn links_api(&self, issue_id: &'a str) -> IssueLinksApi<'a> {
        IssueLinksApi { client: self.client, issue_id }
    }

    pub fn custom_fields_api(&self, issue_id: &'a str) -> IssueCustomFieldsApi<'a> {
        IssueCustomFieldsApi { client: self.client, issue_id }
    }

    pub fn tags_api(&self, issue_id: &str) -> AttachedTagsApi<'a> {
        AttachedTagsApi {
            client: self.client,
            base: format!("{ENDPOINT_ISSUES}/{issue_id}/tags", issue_id = esc(issue_id)),
        }
    }

    pub fn time_tracking_api(&self, issue_id: &'a str) -> IssueTimeTrackingApi<'a> {
        IssueTimeTrackingApi { client: self.client, issue_id }
    }

    pub fn project_api(&self, issue_id: &'a str) -> IssueProjectApi<'a> {
        IssueProjectApi { client: self.client, issue_id }
    }
    pub fn vcs_changes_api(&self, issue_id: &'a str) -> IssueVcsChangesApi<'a> {
        IssueVcsChangesApi { client: self.client, issue_id }
    }

    pub async fn get(&self, issue_id: &str, fields: Option<FieldsQuery>) -> crate::Result<Issue> {
        self.client
            .get(
                format!("{}/{issue_id}", ENDPOINT_ISSUES, issue_id = esc(issue_id)).as_str(),
                fields.as_ref(),
            )
            .await
    }

    /// Sprints the issue is on, across every board.
    pub async fn sprints(&self, issue_id: &str, params: ListParams) -> crate::Result<Vec<Sprint>> {
        let query = params.into_query();
        self.client
            .get(format!("{ENDPOINT_ISSUES}/{}/sprints", esc(issue_id)).as_str(), Some(&query))
            .await
    }

    /// Every matching issue, page by page; see [`Pager`]. `top`/`skip` in `params` are ignored.
    pub fn pager(&self, params: IssueSearchParams, page_size: i64) -> Pager<'a, Issue> {
        Pager::new(self.client, ENDPOINT_ISSUES, params.into_query(), page_size)
    }

    pub async fn list(&self, params: IssueSearchParams) -> crate::Result<Vec<Issue>> {
        let query = params.into_query();
        self.client.get(ENDPOINT_ISSUES, Some(&query)).await
    }

    pub async fn create(&self, issue: &Issue, params: MutationParams) -> crate::Result<Issue> {
        let query = params.into_query();
        self.client.post(ENDPOINT_ISSUES, Some(&query), issue).await
    }

    pub async fn update(
        &self,
        issue_id: &str,
        issue: &Issue,
        params: MutationParams,
    ) -> crate::Result<Issue> {
        let query = params.into_query();
        self.client
            .post(
                format!("{}/{issue_id}", ENDPOINT_ISSUES, issue_id = esc(issue_id)).as_str(),
                Some(&query),
                issue,
            )
            .await
    }

    pub async fn count(
        &self,
        body: &IssueCountResponse,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<IssueCountResponse> {
        let query = fields_query(fields);
        self.client.post(ENDPOINT_ISSUES_COUNT, Some(&query), body).await
    }

    pub async fn delete(&self, issue_id: &str) -> crate::Result<()> {
        self.client
            .delete(format!("{}/{issue_id}", ENDPOINT_ISSUES, issue_id = esc(issue_id)).as_str())
            .await
    }
}
