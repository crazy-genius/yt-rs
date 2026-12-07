use crate::clients::esc;
use crate::clients::params::{ListParams, MutationParams};
use crate::constants::ENDPOINT_ISSUES;
use crate::{FieldsQuery, IssueTimeTracker, IssueWorkItem, YouTrackClient};

pub struct IssueTimeTrackingApi<'a> {
    pub(crate) client: &'a YouTrackClient,
    pub(crate) issue_id: &'a str,
}
impl<'a> IssueTimeTrackingApi<'a> {
    fn base(&self) -> String {
        format!("{}/{}/timeTracking", ENDPOINT_ISSUES, esc(self.issue_id))
    }

    pub fn work_items_api(&self) -> IssueWorkItemsApi<'a> {
        IssueWorkItemsApi { client: self.client, issue_id: self.issue_id }
    }

    pub async fn get(&self, fields: Option<FieldsQuery>) -> crate::Result<IssueTimeTracker> {
        self.client.get(self.base().as_str(), fields.as_ref()).await
    }
}

pub struct IssueWorkItemsApi<'a> {
    pub(crate) client: &'a YouTrackClient,
    pub(crate) issue_id: &'a str,
}
impl<'a> IssueWorkItemsApi<'a> {
    fn base(&self) -> String {
        format!("{}/{}/timeTracking/workItems", ENDPOINT_ISSUES, esc(self.issue_id))
    }

    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<IssueWorkItem>> {
        let query = params.into_query();
        self.client.get(self.base().as_str(), Some(&query)).await
    }

    pub async fn get(
        &self,
        work_item_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<IssueWorkItem> {
        self.client
            .get(
                format!("{}/{work_item_id}", self.base(), work_item_id = esc(work_item_id))
                    .as_str(),
                fields.as_ref(),
            )
            .await
    }

    pub async fn create(
        &self,
        item: &IssueWorkItem,
        params: MutationParams,
    ) -> crate::Result<IssueWorkItem> {
        let query = params.into_query();
        self.client.post(self.base().as_str(), Some(&query), item).await
    }

    pub async fn update(
        &self,
        work_item_id: &str,
        item: &IssueWorkItem,
        params: MutationParams,
    ) -> crate::Result<IssueWorkItem> {
        let query = params.into_query();
        self.client
            .post(
                format!("{}/{work_item_id}", self.base(), work_item_id = esc(work_item_id))
                    .as_str(),
                Some(&query),
                item,
            )
            .await
    }

    pub async fn delete(&self, work_item_id: &str) -> crate::Result<()> {
        self.client
            .delete(
                format!("{}/{work_item_id}", self.base(), work_item_id = esc(work_item_id))
                    .as_str(),
            )
            .await
    }
}
