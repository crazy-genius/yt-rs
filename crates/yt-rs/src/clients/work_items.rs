use crate::clients::esc;
use crate::clients::params::WorkItemSearchParams;
use crate::constants::ENDPOINT_WORK_ITEMS;
use crate::{FieldsQuery, IssueWorkItem, Pager, YouTrackClient};

/// Read-only reporting across every issue. Logging and editing time happens on
/// the issue itself — `issues_api().time_tracking_api(id).work_items_api()`.
pub struct WorkItemsApi<'a> {
    pub(crate) client: &'a YouTrackClient,
}
impl<'a> WorkItemsApi<'a> {
    pub async fn list(&self, params: WorkItemSearchParams) -> crate::Result<Vec<IssueWorkItem>> {
        let query = params.into_query();
        self.client.get(ENDPOINT_WORK_ITEMS, Some(&query)).await
    }

    /// Every matching work item, page by page; see [`Pager`]. `top`/`skip` in `params` are ignored.
    pub fn pager(&self, params: WorkItemSearchParams, page_size: i64) -> Pager<'a, IssueWorkItem> {
        Pager::new(self.client, ENDPOINT_WORK_ITEMS, params.into_query(), page_size)
    }

    pub async fn get(
        &self,
        work_item_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<IssueWorkItem> {
        self.client
            .get(
                format!("{ENDPOINT_WORK_ITEMS}/{work_item_id}", work_item_id = esc(work_item_id))
                    .as_str(),
                fields.as_ref(),
            )
            .await
    }
}
