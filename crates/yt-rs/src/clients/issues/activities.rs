use crate::clients::issues::{ActivityPageParams, ActivityParams};
use crate::constants::ENDPOINT_ISSUES;
use crate::{ActivityCursorPage, ActivityItem, FieldsQuery, YoutrackClient};

pub struct IssueActivitiesApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
    pub(crate) issue_id: &'a str,
}
impl<'a> IssueActivitiesApi<'a> {
    fn base(&self) -> String {
        format!("{}/{}/activities", ENDPOINT_ISSUES, self.issue_id)
    }

    pub async fn list(&self, params: ActivityParams) -> crate::Result<Vec<ActivityItem>> {
        let query = params.into_query();
        self.internal.get(self.base().as_str(), Some(&query)).await
    }

    pub async fn get(
        &self,
        activity_item_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<ActivityItem> {
        self.internal
            .get(format!("{}/{activity_item_id}", self.base()).as_str(), fields.as_ref())
            .await
    }

    pub async fn page(&self, params: ActivityPageParams) -> crate::Result<ActivityCursorPage> {
        let query = params.into_query();
        self.internal
            .get(
                format!("{}/{}/activitiesPage", ENDPOINT_ISSUES, self.issue_id).as_str(),
                Some(&query),
            )
            .await
    }
}
