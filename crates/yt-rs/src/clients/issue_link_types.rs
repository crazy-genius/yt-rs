use crate::clients::esc;
use crate::clients::params::ListParams;
use crate::constants::ENDPOINT_ISSUE_LINK_TYPES;
use crate::{FieldsQuery, IssueLinkType, YouTrackClient};

/// The link vocabulary of the instance — `Relates to`, `Duplicates`, and any
/// custom types. Linking two issues is [`crate::IssueLinksApi`], not this.
pub struct IssueLinkTypesApi<'a> {
    pub(crate) client: &'a YouTrackClient,
}
impl<'a> IssueLinkTypesApi<'a> {
    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<IssueLinkType>> {
        let query = params.into_query();
        self.client.get(ENDPOINT_ISSUE_LINK_TYPES, Some(&query)).await
    }

    pub async fn get(
        &self,
        link_type_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<IssueLinkType> {
        self.client
            .get(
                format!(
                    "{ENDPOINT_ISSUE_LINK_TYPES}/{link_type_id}",
                    link_type_id = esc(link_type_id)
                )
                .as_str(),
                fields.as_ref(),
            )
            .await
    }

    pub async fn create(
        &self,
        link_type: &IssueLinkType,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<IssueLinkType> {
        self.client.post(ENDPOINT_ISSUE_LINK_TYPES, fields.as_ref(), link_type).await
    }

    pub async fn update(
        &self,
        link_type_id: &str,
        link_type: &IssueLinkType,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<IssueLinkType> {
        self.client
            .post(
                format!(
                    "{ENDPOINT_ISSUE_LINK_TYPES}/{link_type_id}",
                    link_type_id = esc(link_type_id)
                )
                .as_str(),
                fields.as_ref(),
                link_type,
            )
            .await
    }

    pub async fn delete(&self, link_type_id: &str) -> crate::Result<()> {
        self.client
            .delete(
                format!(
                    "{ENDPOINT_ISSUE_LINK_TYPES}/{link_type_id}",
                    link_type_id = esc(link_type_id)
                )
                .as_str(),
            )
            .await
    }
}
