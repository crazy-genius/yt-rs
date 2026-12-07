use crate::constants::ENDPOINT_SEARCH_ASSIST;
use crate::{FieldsQuery, SearchSuggestions, YouTrackClient};

/// Autocomplete for the issue search box: send a partial `query` plus the
/// `caret` position, get back `suggestions`. The command-language equivalent is
/// `commands_api().assist(…)`.
pub struct SearchApi<'a> {
    pub(crate) client: &'a YouTrackClient,
}
impl<'a> SearchApi<'a> {
    pub async fn assist(
        &self,
        suggestions: &SearchSuggestions,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<SearchSuggestions> {
        self.client.post(ENDPOINT_SEARCH_ASSIST, fields.as_ref(), suggestions).await
    }
}
