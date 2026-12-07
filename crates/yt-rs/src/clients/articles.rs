use crate::clients::esc;
mod attachments;
pub use attachments::*;
mod comments;
pub use comments::*;

use crate::clients::params::{ListParams, MutationParams};
use crate::constants::ENDPOINT_ARTICLES;
use crate::{Article, AttachedTagsApi, FieldsQuery, Pager, YouTrackClient};

pub struct ArticlesApi<'a> {
    pub(crate) client: &'a YouTrackClient,
}
impl<'a> ArticlesApi<'a> {
    pub fn comments_api(&self, article_id: &'a str) -> ArticleCommentsApi<'a> {
        ArticleCommentsApi { client: self.client, article_id }
    }

    pub fn attachments_api(&self, article_id: &'a str) -> ArticleAttachmentsApi<'a> {
        ArticleAttachmentsApi { client: self.client, article_id }
    }

    pub fn tags_api(&self, article_id: &str) -> AttachedTagsApi<'a> {
        AttachedTagsApi {
            client: self.client,
            base: format!("{ENDPOINT_ARTICLES}/{article_id}/tags", article_id = esc(article_id)),
        }
    }

    pub fn child_articles_api(&self, article_id: &'a str) -> ChildArticlesApi<'a> {
        ChildArticlesApi { client: self.client, article_id }
    }

    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<Article>> {
        let query = params.into_query();
        self.client.get(ENDPOINT_ARTICLES, Some(&query)).await
    }

    /// Every article, page by page; see [`Pager`]. `top`/`skip` in `params` are ignored.
    pub fn pager(&self, params: ListParams, page_size: i64) -> Pager<'a, Article> {
        Pager::new(self.client, ENDPOINT_ARTICLES, params.into_query(), page_size)
    }

    pub async fn get(
        &self,
        article_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<Article> {
        self.client
            .get(
                format!("{}/{article_id}", ENDPOINT_ARTICLES, article_id = esc(article_id))
                    .as_str(),
                fields.as_ref(),
            )
            .await
    }

    pub async fn create(
        &self,
        article: &Article,
        params: MutationParams,
    ) -> crate::Result<Article> {
        let query = params.into_query();
        self.client.post(ENDPOINT_ARTICLES, Some(&query), article).await
    }

    pub async fn update(
        &self,
        article_id: &str,
        article: &Article,
        params: MutationParams,
    ) -> crate::Result<Article> {
        let query = params.into_query();
        self.client
            .post(
                format!("{}/{article_id}", ENDPOINT_ARTICLES, article_id = esc(article_id))
                    .as_str(),
                Some(&query),
                article,
            )
            .await
    }

    pub async fn delete(&self, article_id: &str) -> crate::Result<()> {
        self.client
            .delete(
                format!("{}/{article_id}", ENDPOINT_ARTICLES, article_id = esc(article_id))
                    .as_str(),
            )
            .await
    }

    pub async fn parent(
        &self,
        article_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<Article> {
        self.client
            .get(
                format!(
                    "{}/{article_id}/parentArticle",
                    ENDPOINT_ARTICLES,
                    article_id = esc(article_id)
                )
                .as_str(),
                fields.as_ref(),
            )
            .await
    }
}

pub struct ChildArticlesApi<'a> {
    pub(crate) client: &'a YouTrackClient,
    pub(crate) article_id: &'a str,
}
impl<'a> ChildArticlesApi<'a> {
    fn base(&self) -> String {
        format!("{}/{}/childArticles", ENDPOINT_ARTICLES, esc(self.article_id))
    }

    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<Article>> {
        let query = params.into_query();
        self.client.get(self.base().as_str(), Some(&query)).await
    }

    pub async fn get(&self, child_id: &str, fields: Option<FieldsQuery>) -> crate::Result<Article> {
        self.client
            .get(
                format!("{}/{child_id}", self.base(), child_id = esc(child_id)).as_str(),
                fields.as_ref(),
            )
            .await
    }

    /// Creates a new child article, or attaches an existing one when `article`
    /// carries only an `id`.
    pub async fn add(&self, article: &Article, params: MutationParams) -> crate::Result<Article> {
        let query = params.into_query();
        self.client.post(self.base().as_str(), Some(&query), article).await
    }

    pub async fn update(
        &self,
        child_id: &str,
        article: &Article,
        params: MutationParams,
    ) -> crate::Result<Article> {
        let query = params.into_query();
        self.client
            .post(
                format!("{}/{child_id}", self.base(), child_id = esc(child_id)).as_str(),
                Some(&query),
                article,
            )
            .await
    }

    /// Detaches the child article from its parent; the article itself is kept.
    pub async fn remove(&self, child_id: &str) -> crate::Result<()> {
        self.client
            .delete(format!("{}/{child_id}", self.base(), child_id = esc(child_id)).as_str())
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::AuthorizationFlow;
    use reqwest::Client;

    fn client() -> YouTrackClient {
        YouTrackClient::new(
            Client::new(),
            "https://yt.example.com",
            AuthorizationFlow::PermanentBearerToken(String::new()),
        )
        .unwrap()
    }

    #[test]
    fn sub_resource_paths_join_under_api_prefix() {
        let c = client();
        let api = ArticlesApi { client: &c };
        for (path, expected) in [
            (
                api.child_articles_api("42-1").base(),
                "https://yt.example.com/api/articles/42-1/childArticles",
            ),
            (api.comments_api("42-1").base(), "https://yt.example.com/api/articles/42-1/comments"),
            (
                api.comments_api("42-1").reactions_api("4-7").base.clone(),
                "https://yt.example.com/api/articles/42-1/comments/4-7/reactions",
            ),
            (
                api.attachments_api("42-1").base(),
                "https://yt.example.com/api/articles/42-1/attachments",
            ),
            (api.tags_api("42-1").base.clone(), "https://yt.example.com/api/articles/42-1/tags"),
        ] {
            assert_eq!(c.base_uri.join(&path).unwrap().as_str(), expected);
        }
    }
}
