use crate::clients::esc;
use crate::clients::params::{ListParams, MutationParams, fields_query};
use crate::constants::ENDPOINT_AGILES;
use crate::{Agile, FieldsQuery, Sprint, YouTrackClient};

pub struct AgilesApi<'a> {
    pub(crate) client: &'a YouTrackClient,
}
impl<'a> AgilesApi<'a> {
    pub fn sprints_api(&self, agile_id: &str) -> AgileSprintsApi<'a> {
        AgileSprintsApi {
            client: self.client,
            base: format!("{ENDPOINT_AGILES}/{agile_id}/sprints", agile_id = esc(agile_id)),
        }
    }

    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<Agile>> {
        let query = params.into_query();
        self.client.get(ENDPOINT_AGILES, Some(&query)).await
    }

    /// `template` is a board template id (`kanban`, `scrum`, …); `None` creates
    /// an empty board.
    pub async fn create(
        &self,
        agile: &Agile,
        template: Option<&str>,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<Agile> {
        let mut query = fields_query(fields);
        if let Some(template) = template {
            query.push(("template", template.to_owned()));
        }
        self.client.post(ENDPOINT_AGILES, Some(&query), agile).await
    }

    pub async fn get(&self, agile_id: &str, fields: Option<FieldsQuery>) -> crate::Result<Agile> {
        self.client
            .get(
                format!("{ENDPOINT_AGILES}/{agile_id}", agile_id = esc(agile_id)).as_str(),
                fields.as_ref(),
            )
            .await
    }

    pub async fn update(
        &self,
        agile_id: &str,
        agile: &Agile,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<Agile> {
        self.client
            .post(
                format!("{ENDPOINT_AGILES}/{agile_id}", agile_id = esc(agile_id)).as_str(),
                fields.as_ref(),
                agile,
            )
            .await
    }

    pub async fn delete(&self, agile_id: &str) -> crate::Result<()> {
        self.client
            .delete(format!("{ENDPOINT_AGILES}/{agile_id}", agile_id = esc(agile_id)).as_str())
            .await
    }
}

pub struct AgileSprintsApi<'a> {
    pub(crate) client: &'a YouTrackClient,
    pub(crate) base: String,
}
impl<'a> AgileSprintsApi<'a> {
    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<Sprint>> {
        let query = params.into_query();
        self.client.get(&self.base, Some(&query)).await
    }

    pub async fn get(&self, sprint_id: &str, fields: Option<FieldsQuery>) -> crate::Result<Sprint> {
        self.client
            .get(
                format!("{}/{sprint_id}", self.base, sprint_id = esc(sprint_id)).as_str(),
                fields.as_ref(),
            )
            .await
    }

    pub async fn create(&self, sprint: &Sprint, params: MutationParams) -> crate::Result<Sprint> {
        let query = params.into_query();
        self.client.post(&self.base, Some(&query), sprint).await
    }

    pub async fn update(
        &self,
        sprint_id: &str,
        sprint: &Sprint,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<Sprint> {
        self.client
            .post(
                format!("{}/{sprint_id}", self.base, sprint_id = esc(sprint_id)).as_str(),
                fields.as_ref(),
                sprint,
            )
            .await
    }

    pub async fn delete(&self, sprint_id: &str) -> crate::Result<()> {
        self.client
            .delete(format!("{}/{sprint_id}", self.base, sprint_id = esc(sprint_id)).as_str())
            .await
    }
}
