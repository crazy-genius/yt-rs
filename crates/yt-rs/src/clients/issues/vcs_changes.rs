use crate::clients::esc;
use crate::clients::params::{ListParams, MutationParams};
use crate::constants::ENDPOINT_ISSUES;
use crate::{FieldsQuery, VcsChange, YouTrackClient};

pub struct IssueVcsChangesApi<'a> {
    pub(crate) client: &'a YouTrackClient,
    pub(crate) issue_id: &'a str,
}
impl<'a> IssueVcsChangesApi<'a> {
    fn base(&self) -> String {
        format!("{}/{}/vcsChanges", ENDPOINT_ISSUES, esc(self.issue_id))
    }

    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<VcsChange>> {
        let query = params.into_query();
        self.client.get(self.base().as_str(), Some(&query)).await
    }

    pub async fn get(
        &self,
        vcs_change_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<VcsChange> {
        self.client
            .get(
                format!("{}/{vcs_change_id}", self.base(), vcs_change_id = esc(vcs_change_id))
                    .as_str(),
                fields.as_ref(),
            )
            .await
    }

    pub async fn create(
        &self,
        change: &VcsChange,
        params: MutationParams,
    ) -> crate::Result<VcsChange> {
        let query = params.into_query();
        self.client.post(self.base().as_str(), Some(&query), change).await
    }

    pub async fn update(
        &self,
        vcs_change_id: &str,
        change: &VcsChange,
        params: MutationParams,
    ) -> crate::Result<VcsChange> {
        let query = params.into_query();
        self.client
            .post(
                format!("{}/{vcs_change_id}", self.base(), vcs_change_id = esc(vcs_change_id))
                    .as_str(),
                Some(&query),
                change,
            )
            .await
    }

    pub async fn delete(&self, vcs_change_id: &str) -> crate::Result<()> {
        self.client
            .delete(
                format!("{}/{vcs_change_id}", self.base(), vcs_change_id = esc(vcs_change_id))
                    .as_str(),
            )
            .await
    }
}
