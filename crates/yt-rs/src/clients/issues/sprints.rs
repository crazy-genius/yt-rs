use crate::clients::esc;
use crate::clients::params::ListParams;
use crate::constants::ENDPOINT_ISSUES;
use crate::{Sprint, YoutrackClient};

pub struct IssueSprintsApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
    pub(crate) issue_id: &'a str,
}
impl<'a> IssueSprintsApi<'a> {
    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<Sprint>> {
        let query = params.into_query();
        self.internal
            .get(
                format!("{}/{}/sprints", ENDPOINT_ISSUES, esc(self.issue_id)).as_str(),
                Some(&query),
            )
            .await
    }
}
