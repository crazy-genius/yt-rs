use crate::clients::params::ListParams;
use crate::{FieldsQuery, Tag, YoutrackClient};

/// Tags attached to an entity. Issues and articles expose the same four
/// operations under different paths, so they share one client — reach it through
/// `issues_api().tags_api(id)` or `articles_api().tags_api(id)`.
pub struct TagsApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
    pub(crate) base: String,
}
impl<'a> TagsApi<'a> {
    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<Tag>> {
        let query = params.into_query();
        self.internal.get(&self.base, Some(&query)).await
    }

    pub async fn get(&self, tag_id: &str, fields: Option<FieldsQuery>) -> crate::Result<Tag> {
        self.internal.get(format!("{}/{tag_id}", self.base).as_str(), fields.as_ref()).await
    }

    /// Attaches an existing tag; it is not created here.
    pub async fn add(&self, tag: &Tag, fields: Option<FieldsQuery>) -> crate::Result<Tag> {
        self.internal.post(&self.base, fields.as_ref(), tag).await
    }

    pub async fn remove(&self, tag_id: &str) -> crate::Result<()> {
        self.internal.delete(format!("{}/{tag_id}", self.base).as_str()).await
    }
}
