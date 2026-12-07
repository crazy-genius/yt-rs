use crate::clients::esc;
use crate::clients::params::{ActivityPageParams, ActivityParams};
use crate::constants::{ENDPOINT_ACTIVITIES, ENDPOINT_ACTIVITIES_PAGE};
use crate::{ActivityCursorPage, ActivityItem, FieldsQuery, YoutrackClient};

/// The instance-wide activity feed. Narrow it with `ActivityParams::issue_query`
/// or `category`; for one issue's history use `issues_api().activities_api(id)`.
pub struct ActivitiesApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
}
impl<'a> ActivitiesApi<'a> {
    pub async fn list(&self, params: ActivityParams) -> crate::Result<Vec<ActivityItem>> {
        let query = params.into_query();
        self.internal.get(ENDPOINT_ACTIVITIES, Some(&query)).await
    }

    pub async fn get(
        &self,
        activity_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<ActivityItem> {
        self.internal
            .get(
                format!("{ENDPOINT_ACTIVITIES}/{activity_id}", activity_id = esc(activity_id))
                    .as_str(),
                fields.as_ref(),
            )
            .await
    }

    /// Cursor paging: feed the `after_cursor` of one page back as
    /// `ActivityPageParams::cursor` to get the next.
    pub async fn page(&self, params: ActivityPageParams) -> crate::Result<ActivityCursorPage> {
        let query = params.into_query();
        self.internal.get(ENDPOINT_ACTIVITIES_PAGE, Some(&query)).await
    }
}
