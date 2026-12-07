use crate::clients::esc;
use crate::clients::params::{ListParams, MutationParams};
use crate::constants::ENDPOINT_ISSUES;
use crate::{FieldsQuery, IssueCustomField, YouTrackClient};

pub struct IssueCustomFieldsApi<'a> {
    pub(crate) client: &'a YouTrackClient,
    pub(crate) issue_id: &'a str,
}
impl<'a> IssueCustomFieldsApi<'a> {
    fn base(&self) -> String {
        format!("{}/{}/customFields", ENDPOINT_ISSUES, esc(self.issue_id))
    }

    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<IssueCustomField>> {
        let query = params.into_query();
        self.client.get(self.base().as_str(), Some(&query)).await
    }

    pub async fn get(
        &self,
        field_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<IssueCustomField> {
        self.client
            .get(
                format!("{}/{field_id}", self.base(), field_id = esc(field_id)).as_str(),
                fields.as_ref(),
            )
            .await
    }

    pub async fn update(
        &self,
        field_id: &str,
        field: &IssueCustomField,
        params: MutationParams,
    ) -> crate::Result<IssueCustomField> {
        let query = params.into_query();
        self.client
            .post(
                format!("{}/{field_id}", self.base(), field_id = esc(field_id)).as_str(),
                Some(&query),
                field,
            )
            .await
    }
}
