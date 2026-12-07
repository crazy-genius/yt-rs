use super::{Pager, YouTrackClient};
use crate::clients::esc;
use crate::clients::params::ListParams;
use crate::constants::ENDPOINT_USERS;
use crate::models::{
    FieldsQuery, GeneralUserProfile, NotificationsUserProfile, SavedQuery, Tag,
    TimeTrackingUserProfile, User,
};
use serde::Serialize;
use serde::de::DeserializeOwned;

pub struct UsersApi<'a> {
    pub(crate) client: &'a YouTrackClient,
}
impl<'a> UsersApi<'a> {
    pub fn profiles_api(&self, user_id: &'a str) -> UserProfilesApi<'a> {
        UserProfilesApi { client: self.client, user_id }
    }

    /// The authenticated user. Comes back as the `Me` variant of [`User`], so the
    /// shared accessors (`id()`, `login()`, …) work on it.
    pub async fn me(&self, fields: Option<FieldsQuery>) -> crate::Result<User> {
        self.client.get(format!("{ENDPOINT_USERS}/me").as_str(), fields.as_ref()).await
    }

    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<User>> {
        let query = params.into_query();
        self.client.get(ENDPOINT_USERS, Some(&query)).await
    }

    /// Every user, page by page; see [`Pager`]. `top`/`skip` in `params` are ignored.
    pub fn pager(&self, params: ListParams, page_size: i64) -> Pager<'a, User> {
        Pager::new(self.client, ENDPOINT_USERS, params.into_query(), page_size)
    }

    pub async fn get(&self, user_id: &str, fields: Option<FieldsQuery>) -> crate::Result<User> {
        self.client
            .get(
                format!("{ENDPOINT_USERS}/{user_id}", user_id = esc(user_id)).as_str(),
                fields.as_ref(),
            )
            .await
    }

    pub async fn saved_queries(
        &self,
        user_id: &str,
        params: ListParams,
    ) -> crate::Result<Vec<SavedQuery>> {
        let query = params.into_query();
        self.client
            .get(
                format!("{ENDPOINT_USERS}/{user_id}/savedQueries", user_id = esc(user_id)).as_str(),
                Some(&query),
            )
            .await
    }

    pub async fn tags(&self, user_id: &str, params: ListParams) -> crate::Result<Vec<Tag>> {
        let query = params.into_query();
        self.client
            .get(
                format!("{ENDPOINT_USERS}/{user_id}/tags", user_id = esc(user_id)).as_str(),
                Some(&query),
            )
            .await
    }
}

pub struct UserProfilesApi<'a> {
    pub(crate) client: &'a YouTrackClient,
    pub(crate) user_id: &'a str,
}
impl<'a> UserProfilesApi<'a> {
    /// `kind` is the path segment: `general`, `notifications` or `timetracking`
    /// — note YouTrack spells the last one all lowercase.
    fn path(&self, kind: &str) -> String {
        format!("{}/{}/profiles/{kind}", ENDPOINT_USERS, esc(self.user_id))
    }

    async fn read<T: DeserializeOwned>(
        &self,
        kind: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<T> {
        self.client.get(self.path(kind).as_str(), fields.as_ref()).await
    }

    async fn write<T: Serialize + DeserializeOwned>(
        &self,
        kind: &str,
        profile: &T,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<T> {
        self.client.post(self.path(kind).as_str(), fields.as_ref(), profile).await
    }

    pub async fn general(&self, fields: Option<FieldsQuery>) -> crate::Result<GeneralUserProfile> {
        self.read("general", fields).await
    }

    pub async fn update_general(
        &self,
        profile: &GeneralUserProfile,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<GeneralUserProfile> {
        self.write("general", profile, fields).await
    }

    pub async fn notifications(
        &self,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<NotificationsUserProfile> {
        self.read("notifications", fields).await
    }

    pub async fn update_notifications(
        &self,
        profile: &NotificationsUserProfile,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<NotificationsUserProfile> {
        self.write("notifications", profile, fields).await
    }

    pub async fn time_tracking(
        &self,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<TimeTrackingUserProfile> {
        self.read("timetracking", fields).await
    }

    pub async fn update_time_tracking(
        &self,
        profile: &TimeTrackingUserProfile,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<TimeTrackingUserProfile> {
        self.write("timetracking", profile, fields).await
    }
}
