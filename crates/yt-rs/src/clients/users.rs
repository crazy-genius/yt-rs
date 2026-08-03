use super::YoutrackClient;
use crate::constants::ENDPOINT_USERS;
use crate::models::{FieldsQuery, User};

pub struct UsersApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
}
impl<'a> UsersApi<'a> {
    pub async fn me(&self, fields: Option<FieldsQuery>) -> crate::Result<User> {
        self.internal.get(format!("{}/me", ENDPOINT_USERS).as_str(), fields.as_ref()).await
    }
}
