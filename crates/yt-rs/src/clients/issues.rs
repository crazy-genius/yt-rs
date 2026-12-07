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
mod sprints;
pub use sprints::*;
mod vcs_changes;
pub use vcs_changes::*;

use crate::clients::params::{IssueSearchParams, MutationParams, fields_query};
use crate::constants::{ENDPOINT_ISSUES, ENDPOINT_ISSUES_COUNT};
use crate::{AttachedTagsApi, FieldsQuery, Issue, IssueCountResponse, YoutrackClient};

pub struct IssuesApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
}
impl<'a> IssuesApi<'a> {
    pub fn activities_api(&self, issue_id: &'a str) -> IssueActivitiesApi<'a> {
        IssueActivitiesApi { internal: self.internal, issue_id }
    }

    pub fn comments_api(&self, issue_id: &'a str) -> CommentsApi<'a> {
        CommentsApi { internal: self.internal, issue_id }
    }

    pub fn attachments_api(&self, issue_id: &'a str) -> AttachmentsApi<'a> {
        AttachmentsApi { internal: self.internal, issue_id }
    }

    pub fn links_api(&self, issue_id: &'a str) -> LinksApi<'a> {
        LinksApi { internal: self.internal, issue_id }
    }

    pub fn custom_fields_api(&self, issue_id: &'a str) -> CustomFieldsApi<'a> {
        CustomFieldsApi { internal: self.internal, issue_id }
    }

    pub fn tags_api(&self, issue_id: &str) -> AttachedTagsApi<'a> {
        AttachedTagsApi {
            internal: self.internal,
            base: format!("{ENDPOINT_ISSUES}/{issue_id}/tags", issue_id = esc(issue_id)),
        }
    }

    pub fn time_tracking_api(&self, issue_id: &'a str) -> TimeTrackingApi<'a> {
        TimeTrackingApi { internal: self.internal, issue_id }
    }

    pub fn project_api(&self, issue_id: &'a str) -> IssueProjectApi<'a> {
        IssueProjectApi { internal: self.internal, issue_id }
    }
    pub fn sprints_api(&self, issue_id: &'a str) -> IssueSprintsApi<'a> {
        IssueSprintsApi { internal: self.internal, issue_id }
    }
    pub fn vcs_changes_api(&self, issue_id: &'a str) -> VcsChangesApi<'a> {
        VcsChangesApi { internal: self.internal, issue_id }
    }

    pub async fn get(&self, issue_id: &str, fields: Option<FieldsQuery>) -> crate::Result<Issue> {
        self.internal
            .get(
                format!("{}/{issue_id}", ENDPOINT_ISSUES, issue_id = esc(issue_id)).as_str(),
                fields.as_ref(),
            )
            .await
    }

    pub async fn list(&self, params: IssueSearchParams) -> crate::Result<Vec<Issue>> {
        let query = params.into_query();
        self.internal.get(ENDPOINT_ISSUES, Some(&query)).await
    }

    pub async fn create(&self, issue: &Issue, params: MutationParams) -> crate::Result<Issue> {
        let query = params.into_query();
        self.internal.post(ENDPOINT_ISSUES, Some(&query), issue).await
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
        self.internal.post(ENDPOINT_ISSUES_COUNT, Some(&query), body).await
    }

    pub async fn delete(&self, issue_id: &str) -> crate::Result<()> {
        self.internal
            .delete(format!("{}/{issue_id}", ENDPOINT_ISSUES, issue_id = esc(issue_id)).as_str())
            .await
    }
}
