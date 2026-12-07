use crate::YoutrackClient;
use crate::clients::esc;
use crate::clients::params::ListParams;
use crate::constants::ENDPOINT_ADMIN_PROJECTS;
use crate::models::{FieldsQuery, ProjectTimeTrackingSettings, WorkItemType};

pub struct ProjectTimeTrackingApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
    pub(crate) project_id: &'a str,
}
impl<'a> ProjectTimeTrackingApi<'a> {
    pub(super) fn base(&self) -> String {
        format!("{}/{}/timeTrackingSettings", ENDPOINT_ADMIN_PROJECTS, esc(self.project_id))
    }

    pub fn work_item_types_api(&self) -> ProjectWorkItemTypesApi<'a> {
        ProjectWorkItemTypesApi { internal: self.internal, project_id: self.project_id }
    }

    pub async fn get(
        &self,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<ProjectTimeTrackingSettings> {
        self.internal.get(self.base().as_str(), fields.as_ref()).await
    }

    pub async fn update(
        &self,
        settings: &ProjectTimeTrackingSettings,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<ProjectTimeTrackingSettings> {
        self.internal.post(self.base().as_str(), fields.as_ref(), settings).await
    }
}

pub struct ProjectWorkItemTypesApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
    pub(crate) project_id: &'a str,
}
impl<'a> ProjectWorkItemTypesApi<'a> {
    pub(super) fn base(&self) -> String {
        format!(
            "{}/{}/timeTrackingSettings/workItemTypes",
            ENDPOINT_ADMIN_PROJECTS,
            esc(self.project_id)
        )
    }

    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<WorkItemType>> {
        let query = params.into_query();
        self.internal.get(self.base().as_str(), Some(&query)).await
    }

    pub async fn get(
        &self,
        work_item_type_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<WorkItemType> {
        self.internal
            .get(
                format!(
                    "{}/{work_item_type_id}",
                    self.base(),
                    work_item_type_id = esc(work_item_type_id)
                )
                .as_str(),
                fields.as_ref(),
            )
            .await
    }

    /// Enables a work item type for this project.
    pub async fn add(
        &self,
        work_item_type: &WorkItemType,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<WorkItemType> {
        self.internal.post(self.base().as_str(), fields.as_ref(), work_item_type).await
    }

    pub async fn remove(&self, work_item_type_id: &str) -> crate::Result<()> {
        self.internal
            .delete(
                format!(
                    "{}/{work_item_type_id}",
                    self.base(),
                    work_item_type_id = esc(work_item_type_id)
                )
                .as_str(),
            )
            .await
    }
}
