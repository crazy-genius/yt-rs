use crate::clients::esc;
use crate::clients::params::ListParams;
use crate::constants::ENDPOINT_SAVED_QUERIES;
use crate::{FieldsQuery, SavedQuery, YoutrackClient};

pub struct SavedQueriesApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
}
impl<'a> SavedQueriesApi<'a> {
    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<SavedQuery>> {
        let query = params.into_query();
        self.internal.get(ENDPOINT_SAVED_QUERIES, Some(&query)).await
    }

    pub async fn get(
        &self,
        saved_query_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<SavedQuery> {
        self.internal
            .get(
                format!(
                    "{ENDPOINT_SAVED_QUERIES}/{saved_query_id}",
                    saved_query_id = esc(saved_query_id)
                )
                .as_str(),
                fields.as_ref(),
            )
            .await
    }

    pub async fn create(
        &self,
        saved_query: &SavedQuery,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<SavedQuery> {
        self.internal.post(ENDPOINT_SAVED_QUERIES, fields.as_ref(), saved_query).await
    }

    pub async fn update(
        &self,
        saved_query_id: &str,
        saved_query: &SavedQuery,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<SavedQuery> {
        self.internal
            .post(
                format!(
                    "{ENDPOINT_SAVED_QUERIES}/{saved_query_id}",
                    saved_query_id = esc(saved_query_id)
                )
                .as_str(),
                fields.as_ref(),
                saved_query,
            )
            .await
    }

    pub async fn delete(&self, saved_query_id: &str) -> crate::Result<()> {
        self.internal
            .delete(
                format!(
                    "{ENDPOINT_SAVED_QUERIES}/{saved_query_id}",
                    saved_query_id = esc(saved_query_id)
                )
                .as_str(),
            )
            .await
    }
}
