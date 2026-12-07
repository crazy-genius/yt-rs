use crate::clients::esc;
use crate::clients::params::{ListParams, MutationParams};
use crate::constants::ENDPOINT_ISSUES;
use crate::{FieldsQuery, IssueTimeTracker, IssueWorkItem, YoutrackClient};

pub struct TimeTrackingApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
    pub(crate) issue_id: &'a str,
}
impl<'a> TimeTrackingApi<'a> {
    fn base(&self) -> String {
        format!("{}/{}/timeTracking", ENDPOINT_ISSUES, esc(self.issue_id))
    }
    fn work_items_base(&self) -> String {
        format!("{}/workItems", self.base())
    }

    pub async fn get(&self, fields: Option<FieldsQuery>) -> crate::Result<IssueTimeTracker> {
        self.internal.get(self.base().as_str(), fields.as_ref()).await
    }

    pub async fn list_work_items(&self, params: ListParams) -> crate::Result<Vec<IssueWorkItem>> {
        let query = params.into_query();
        self.internal.get(self.work_items_base().as_str(), Some(&query)).await
    }

    pub async fn get_work_item(
        &self,
        work_item_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<IssueWorkItem> {
        self.internal
            .get(
                format!(
                    "{}/{work_item_id}",
                    self.work_items_base(),
                    work_item_id = esc(work_item_id)
                )
                .as_str(),
                fields.as_ref(),
            )
            .await
    }

    pub async fn create_work_item(
        &self,
        item: &IssueWorkItem,
        params: MutationParams,
    ) -> crate::Result<IssueWorkItem> {
        let query = params.into_query();
        self.internal.post(self.work_items_base().as_str(), Some(&query), item).await
    }

    pub async fn update_work_item(
        &self,
        work_item_id: &str,
        item: &IssueWorkItem,
        params: MutationParams,
    ) -> crate::Result<IssueWorkItem> {
        let query = params.into_query();
        self.internal
            .post(
                format!(
                    "{}/{work_item_id}",
                    self.work_items_base(),
                    work_item_id = esc(work_item_id)
                )
                .as_str(),
                Some(&query),
                item,
            )
            .await
    }

    pub async fn delete_work_item(&self, work_item_id: &str) -> crate::Result<()> {
        self.internal
            .delete(
                format!(
                    "{}/{work_item_id}",
                    self.work_items_base(),
                    work_item_id = esc(work_item_id)
                )
                .as_str(),
            )
            .await
    }
}
