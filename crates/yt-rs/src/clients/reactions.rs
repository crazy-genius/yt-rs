use crate::clients::esc;
use crate::clients::params::ListParams;
use crate::{FieldsQuery, Reaction, YoutrackClient};

/// Reactions on a comment. Issue comments and article comments expose the same
/// four operations under different paths, so they share one client — reach it
/// through `comments_api(id).reactions_api(comment_id)`.
pub struct ReactionsApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
    pub(crate) base: String,
}
impl<'a> ReactionsApi<'a> {
    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<Reaction>> {
        let query = params.into_query();
        self.internal.get(&self.base, Some(&query)).await
    }

    pub async fn get(
        &self,
        reaction_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<Reaction> {
        self.internal
            .get(
                format!("{}/{reaction_id}", self.base, reaction_id = esc(reaction_id)).as_str(),
                fields.as_ref(),
            )
            .await
    }

    pub async fn add(
        &self,
        reaction: &Reaction,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<Reaction> {
        self.internal.post(&self.base, fields.as_ref(), reaction).await
    }

    pub async fn delete(&self, reaction_id: &str) -> crate::Result<()> {
        self.internal
            .delete(format!("{}/{reaction_id}", self.base, reaction_id = esc(reaction_id)).as_str())
            .await
    }
}
