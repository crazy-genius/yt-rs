use crate::YouTrackClient;
use crate::clients::esc;
use crate::clients::params::ListParams;
use crate::constants::ENDPOINT_ADMIN_PROJECTS;
use crate::models::{FieldsQuery, ProjectCustomField};

pub struct ProjectCustomFieldsApi<'a> {
    pub(crate) client: &'a YouTrackClient,
    pub(crate) project_id: &'a str,
}
impl<'a> ProjectCustomFieldsApi<'a> {
    pub(super) fn base(&self) -> String {
        format!("{}/{}/customFields", ENDPOINT_ADMIN_PROJECTS, esc(self.project_id))
    }

    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<ProjectCustomField>> {
        let query = params.into_query();
        self.client.get(self.base().as_str(), Some(&query)).await
    }

    pub async fn get(
        &self,
        field_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<ProjectCustomField> {
        self.client
            .get(
                format!("{}/{field_id}", self.base(), field_id = esc(field_id)).as_str(),
                fields.as_ref(),
            )
            .await
    }

    /// Attaches an existing custom field to the project.
    pub async fn add(
        &self,
        field: &ProjectCustomField,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<ProjectCustomField> {
        self.client.post(self.base().as_str(), fields.as_ref(), field).await
    }

    pub async fn update(
        &self,
        field_id: &str,
        field: &ProjectCustomField,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<ProjectCustomField> {
        self.client
            .post(
                format!("{}/{field_id}", self.base(), field_id = esc(field_id)).as_str(),
                fields.as_ref(),
                field,
            )
            .await
    }

    /// Detaches the field from the project; the field itself is kept.
    pub async fn remove(&self, field_id: &str) -> crate::Result<()> {
        self.client
            .delete(format!("{}/{field_id}", self.base(), field_id = esc(field_id)).as_str())
            .await
    }
}
