use crate::clients::esc;
use crate::clients::params::{ListParams, MutationParams};
use crate::constants::ENDPOINT_ARTICLES;
use crate::{ArticleComment, FieldsQuery, ReactionsApi, YoutrackClient};

pub struct ArticleCommentsApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
    pub(crate) article_id: &'a str,
}
impl<'a> ArticleCommentsApi<'a> {
    pub(super) fn base(&self) -> String {
        format!("{}/{}/comments", ENDPOINT_ARTICLES, esc(self.article_id))
    }

    pub fn reactions_api(&self, comment_id: &str) -> ReactionsApi<'a> {
        ReactionsApi {
            internal: self.internal,
            base: format!("{}/{comment_id}/reactions", self.base(), comment_id = esc(comment_id)),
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
        self.internal
            .get(
                format!("{}/{comment_id}", self.base(), comment_id = esc(comment_id)).as_str(),
                fields.as_ref(),
            )
            .await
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
            .post(
                format!("{}/{comment_id}", self.base(), comment_id = esc(comment_id)).as_str(),
                Some(&query),
                comment,
            )
            .await
    }

    pub async fn delete(&self, comment_id: &str) -> crate::Result<()> {
        self.internal
            .delete(format!("{}/{comment_id}", self.base(), comment_id = esc(comment_id)).as_str())
            .await
    }
}
