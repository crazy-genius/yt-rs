use crate::clients::params::{ListParams, MutationParams};
use crate::constants::ENDPOINT_ISSUES;
use crate::{FieldsQuery, IssueComment, Reaction, YoutrackClient};

pub struct CommentsApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
    pub(crate) issue_id: &'a str,
}
impl<'a> CommentsApi<'a> {
    fn base(&self) -> String {
        format!("{}/{}/comments", ENDPOINT_ISSUES, self.issue_id)
    }

    pub fn reactions_api(&self, comment_id: &'a str) -> CommentReactionsApi<'a> {
        CommentReactionsApi { internal: self.internal, issue_id: self.issue_id, comment_id }
    }

    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<IssueComment>> {
        let query = params.into_query();
        self.internal.get(self.base().as_str(), Some(&query)).await
    }

    pub async fn get(
        &self,
        comment_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<IssueComment> {
        self.internal.get(format!("{}/{comment_id}", self.base()).as_str(), fields.as_ref()).await
    }

    pub async fn create(
        &self,
        comment: &IssueComment,
        params: MutationParams,
    ) -> crate::Result<IssueComment> {
        let query = params.into_query();
        self.internal.post(self.base().as_str(), Some(&query), comment).await
    }

    pub async fn update(
        &self,
        comment_id: &str,
        comment: &IssueComment,
        params: MutationParams,
    ) -> crate::Result<IssueComment> {
        let query = params.into_query();
        self.internal
            .post(format!("{}/{comment_id}", self.base()).as_str(), Some(&query), comment)
            .await
    }

    pub async fn delete(&self, comment_id: &str) -> crate::Result<()> {
        self.internal.delete(format!("{}/{comment_id}", self.base()).as_str()).await
    }
}

pub struct CommentReactionsApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
    pub(crate) issue_id: &'a str,
    pub(crate) comment_id: &'a str,
}
impl<'a> CommentReactionsApi<'a> {
    fn base(&self) -> String {
        format!("{}/{}/comments/{}/reactions", ENDPOINT_ISSUES, self.issue_id, self.comment_id)
    }

    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<Reaction>> {
        let query = params.into_query();
        self.internal.get(self.base().as_str(), Some(&query)).await
    }

    pub async fn get(
        &self,
        reaction_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<Reaction> {
        self.internal.get(format!("{}/{reaction_id}", self.base()).as_str(), fields.as_ref()).await
    }

    pub async fn add(
        &self,
        reaction: &Reaction,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<Reaction> {
        self.internal.post(self.base().as_str(), fields.as_ref(), reaction).await
    }

    pub async fn delete(&self, reaction_id: &str) -> crate::Result<()> {
        self.internal.delete(format!("{}/{reaction_id}", self.base()).as_str()).await
    }
}
