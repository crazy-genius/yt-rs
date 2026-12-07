use crate::clients::esc;
use crate::clients::params::{ListParams, MutationParams};
use crate::constants::ENDPOINT_ISSUES;
use crate::{FieldsQuery, IssueComment, ReactionsApi, YouTrackClient};

pub struct IssueCommentsApi<'a> {
    pub(crate) client: &'a YouTrackClient,
    pub(crate) issue_id: &'a str,
}
impl<'a> IssueCommentsApi<'a> {
    fn base(&self) -> String {
        format!("{}/{}/comments", ENDPOINT_ISSUES, esc(self.issue_id))
    }

    pub fn reactions_api(&self, comment_id: &str) -> ReactionsApi<'a> {
        ReactionsApi {
            client: self.client,
            base: format!("{}/{comment_id}/reactions", self.base(), comment_id = esc(comment_id)),
        }
    }

    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<IssueComment>> {
        let query = params.into_query();
        self.client.get(self.base().as_str(), Some(&query)).await
    }

    pub async fn get(
        &self,
        comment_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<IssueComment> {
        self.client
            .get(
                format!("{}/{comment_id}", self.base(), comment_id = esc(comment_id)).as_str(),
                fields.as_ref(),
            )
            .await
    }

    pub async fn create(
        &self,
        comment: &IssueComment,
        params: MutationParams,
    ) -> crate::Result<IssueComment> {
        let query = params.into_query();
        self.client.post(self.base().as_str(), Some(&query), comment).await
    }

    pub async fn update(
        &self,
        comment_id: &str,
        comment: &IssueComment,
        params: MutationParams,
    ) -> crate::Result<IssueComment> {
        let query = params.into_query();
        self.client
            .post(
                format!("{}/{comment_id}", self.base(), comment_id = esc(comment_id)).as_str(),
                Some(&query),
                comment,
            )
            .await
    }

    pub async fn delete(&self, comment_id: &str) -> crate::Result<()> {
        self.client
            .delete(format!("{}/{comment_id}", self.base(), comment_id = esc(comment_id)).as_str())
            .await
    }
}
