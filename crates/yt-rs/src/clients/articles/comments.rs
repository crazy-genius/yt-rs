use crate::clients::params::{ListParams, MutationParams};
use crate::constants::ENDPOINT_ARTICLES;
use crate::{ArticleComment, FieldsQuery, Reaction, YoutrackClient};

pub struct ArticleCommentsApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
    pub(crate) article_id: &'a str,
}
impl<'a> ArticleCommentsApi<'a> {
    pub(super) fn base(&self) -> String {
        format!("{}/{}/comments", ENDPOINT_ARTICLES, self.article_id)
    }

    pub fn reactions_api(&self, comment_id: &'a str) -> ArticleCommentReactionsApi<'a> {
        ArticleCommentReactionsApi {
            internal: self.internal,
            article_id: self.article_id,
            comment_id,
        }
    }

    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<ArticleComment>> {
        let query = params.into_query();
        self.internal.get(self.base().as_str(), Some(&query)).await
    }

    pub async fn get(
        &self,
        comment_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<ArticleComment> {
        self.internal.get(format!("{}/{comment_id}", self.base()).as_str(), fields.as_ref()).await
    }

    pub async fn create(
        &self,
        comment: &ArticleComment,
        params: MutationParams,
    ) -> crate::Result<ArticleComment> {
        let query = params.into_query();
        self.internal.post(self.base().as_str(), Some(&query), comment).await
    }

    pub async fn update(
        &self,
        comment_id: &str,
        comment: &ArticleComment,
        params: MutationParams,
    ) -> crate::Result<ArticleComment> {
        let query = params.into_query();
        self.internal
            .post(format!("{}/{comment_id}", self.base()).as_str(), Some(&query), comment)
            .await
    }

    pub async fn delete(&self, comment_id: &str) -> crate::Result<()> {
        self.internal.delete(format!("{}/{comment_id}", self.base()).as_str()).await
    }
}

pub struct ArticleCommentReactionsApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
    pub(crate) article_id: &'a str,
    pub(crate) comment_id: &'a str,
}
impl<'a> ArticleCommentReactionsApi<'a> {
    pub(super) fn base(&self) -> String {
        format!("{}/{}/comments/{}/reactions", ENDPOINT_ARTICLES, self.article_id, self.comment_id)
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
