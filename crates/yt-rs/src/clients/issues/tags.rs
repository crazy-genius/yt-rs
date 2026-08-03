use crate::clients::params::ListParams;
use crate::constants::ENDPOINT_ISSUES;
use crate::{FieldsQuery, Tag, YoutrackClient};

pub struct IssueTagsApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
    pub(crate) issue_id: &'a str,
}
impl<'a> IssueTagsApi<'a> {
    fn base(&self) -> String {
        format!("{}/{}/tags", ENDPOINT_ISSUES, self.issue_id)
    }

    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<Tag>> {
        let query = params.into_query();
        self.internal.get(self.base().as_str(), Some(&query)).await
    }

    pub async fn get(&self, tag_id: &str, fields: Option<FieldsQuery>) -> crate::Result<Tag> {
        self.internal.get(format!("{}/{tag_id}", self.base()).as_str(), fields.as_ref()).await
    }

    pub async fn add(&self, tag: &Tag, fields: Option<FieldsQuery>) -> crate::Result<Tag> {
        self.internal.post(self.base().as_str(), fields.as_ref(), tag).await
    }

    pub async fn remove(&self, tag_id: &str) -> crate::Result<()> {
        self.internal.delete(format!("{}/{tag_id}", self.base()).as_str()).await
    }
}
