use crate::clients::esc;
use crate::clients::params::{IssueListParams, ListParams};
use crate::constants::ENDPOINT_TAGS;
use crate::{FieldsQuery, Issue, Tag, YoutrackClient};

/// The instance-wide tag catalogue: creating, renaming and deleting tags, plus
/// the issues each one is on. To put an existing tag on something, use the
/// entity-scoped [`AttachedTagsApi`] instead.
pub struct TagsApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
}
impl<'a> TagsApi<'a> {
    /// `query` filters by tag name, the same box YouTrack's tag picker uses.
    pub async fn list(&self, query: Option<&str>, params: ListParams) -> crate::Result<Vec<Tag>> {
        let mut q = params.into_query();
        if let Some(query) = query {
            q.insert(0, ("query", query.to_owned()));
        }
        self.internal.get(ENDPOINT_TAGS, Some(&q)).await
    }

    pub async fn get(&self, tag_id: &str, fields: Option<FieldsQuery>) -> crate::Result<Tag> {
        self.internal
            .get(
                format!("{ENDPOINT_TAGS}/{tag_id}", tag_id = esc(tag_id)).as_str(),
                fields.as_ref(),
            )
            .await
    }

    pub async fn create(&self, tag: &Tag, fields: Option<FieldsQuery>) -> crate::Result<Tag> {
        self.internal.post(ENDPOINT_TAGS, fields.as_ref(), tag).await
    }

    pub async fn update(
        &self,
        tag_id: &str,
        tag: &Tag,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<Tag> {
        self.internal
            .post(
                format!("{ENDPOINT_TAGS}/{tag_id}", tag_id = esc(tag_id)).as_str(),
                fields.as_ref(),
                tag,
            )
            .await
    }

    pub async fn delete(&self, tag_id: &str) -> crate::Result<()> {
        self.internal
            .delete(format!("{ENDPOINT_TAGS}/{tag_id}", tag_id = esc(tag_id)).as_str())
            .await
    }

    pub async fn issues(&self, tag_id: &str, params: IssueListParams) -> crate::Result<Vec<Issue>> {
        let query = params.into_query();
        self.internal
            .get(
                format!("{ENDPOINT_TAGS}/{tag_id}/issues", tag_id = esc(tag_id)).as_str(),
                Some(&query),
            )
            .await
    }
}

/// Tags on one entity. Issues and articles expose the same four operations under
/// different paths, so they share this client — reach it through
/// `issues_api().tags_api(id)` or `articles_api().tags_api(id)`.
pub struct AttachedTagsApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
    pub(crate) base: String,
}
impl<'a> AttachedTagsApi<'a> {
    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<Tag>> {
        let query = params.into_query();
        self.internal.get(&self.base, Some(&query)).await
    }

    pub async fn get(&self, tag_id: &str, fields: Option<FieldsQuery>) -> crate::Result<Tag> {
        self.internal
            .get(format!("{}/{tag_id}", self.base, tag_id = esc(tag_id)).as_str(), fields.as_ref())
            .await
    }

    /// Attaches an existing tag. To create one, use [`TagsApi::create`].
    pub async fn add(&self, tag: &Tag, fields: Option<FieldsQuery>) -> crate::Result<Tag> {
        self.internal.post(&self.base, fields.as_ref(), tag).await
    }

    /// Detaches the tag from this entity; the tag itself is kept.
    pub async fn remove(&self, tag_id: &str) -> crate::Result<()> {
        self.internal.delete(format!("{}/{tag_id}", self.base, tag_id = esc(tag_id)).as_str()).await
    }
}
