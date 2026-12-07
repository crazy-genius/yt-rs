use crate::clients::esc;
use crate::clients::params::MutationParams;
use crate::constants::ENDPOINT_ISSUES;
use crate::{FieldsQuery, Project, YouTrackClient};

pub struct IssueProjectApi<'a> {
    pub(crate) client: &'a YouTrackClient,
    pub(crate) issue_id: &'a str,
}
impl<'a> IssueProjectApi<'a> {
    fn base(&self) -> String {
        format!("{}/{}/project", ENDPOINT_ISSUES, esc(self.issue_id))
    }

    pub async fn get(&self, fields: Option<FieldsQuery>) -> crate::Result<Project> {
        self.client.get(self.base().as_str(), fields.as_ref()).await
    }

    pub async fn update(
        &self,
        project: &Project,
        params: MutationParams,
    ) -> crate::Result<Project> {
        let query = params.into_query();
        self.client.post(self.base().as_str(), Some(&query), project).await
    }
}
