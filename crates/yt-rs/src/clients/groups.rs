use crate::clients::esc;
use crate::clients::params::ListParams;
use crate::constants::ENDPOINT_GROUPS;
use crate::{FieldsQuery, UserGroup, YoutrackClient};

/// Read-only: YouTrack exposes group management through Hub, not this API.
pub struct GroupsApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
}
impl<'a> GroupsApi<'a> {
    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<UserGroup>> {
        let query = params.into_query();
        self.internal.get(ENDPOINT_GROUPS, Some(&query)).await
    }

    pub async fn get(
        &self,
        group_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<UserGroup> {
        self.internal
            .get(
                format!("{ENDPOINT_GROUPS}/{group_id}", group_id = esc(group_id)).as_str(),
                fields.as_ref(),
            )
            .await
    }
}
