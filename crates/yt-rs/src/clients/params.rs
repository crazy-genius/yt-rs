//! Request-shaping types shared by every resource client.

use crate::FieldsQuery;

/// Query for an endpoint whose only parameter is `fields`, in the same
/// `Vec<(name, value)>` shape the params builders produce.
pub(crate) fn fields_query(fields: Option<FieldsQuery>) -> Vec<(&'static str, String)> {
    fields.map(|f| vec![("fields", f.into_field_value())]).unwrap_or_default()
}

#[derive(Default)]
pub struct ListParams {
    top: Option<i64>,
    skip: Option<i64>,
    fields: Option<FieldsQuery>,
}
impl ListParams {
    pub fn top(mut self, v: i64) -> Self {
        self.top = Some(v);
        self
    }
    pub fn skip(mut self, v: i64) -> Self {
        self.skip = Some(v);
        self
    }
    pub fn fields(mut self, v: FieldsQuery) -> Self {
        self.fields = Some(v);
        self
    }
    pub(crate) fn into_query(self) -> Vec<(&'static str, String)> {
        let mut q = Vec::new();
        if let Some(t) = self.top {
            q.push(("$top", t.to_string()));
        }
        if let Some(s) = self.skip {
            q.push(("$skip", s.to_string()));
        }
        if let Some(f) = self.fields {
            q.push(("fields", f.into_field_value()));
        }
        q
    }
}

#[derive(Default)]
pub struct MutationParams {
    mute_update_notifications: Option<bool>,
    draft_id: Option<String>,
    fields: Option<FieldsQuery>,
}
impl MutationParams {
    pub fn mute(mut self, v: bool) -> Self {
        self.mute_update_notifications = Some(v);
        self
    }
    pub fn draft_id(mut self, v: impl Into<String>) -> Self {
        self.draft_id = Some(v.into());
        self
    }
    pub fn fields(mut self, v: FieldsQuery) -> Self {
        self.fields = Some(v);
        self
    }
    pub(crate) fn into_query(self) -> Vec<(&'static str, String)> {
        let mut q = Vec::new();
        if let Some(m) = self.mute_update_notifications {
            q.push(("muteUpdateNotifications", m.to_string()));
        }
        if let Some(d) = self.draft_id {
            q.push(("draftId", d));
        }
        if let Some(f) = self.fields {
            q.push(("fields", f.into_field_value()));
        }
        q
    }
}

/// One file of a multipart attachment upload.
pub struct AttachmentUpload {
    pub file_name: String,
    pub bytes: Vec<u8>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_params_emits_only_set_fields() {
        let q = ListParams::default().top(10).skip(5).into_query();
        assert_eq!(q, vec![("$top", "10".to_string()), ("$skip", "5".to_string())]);
    }

    #[test]
    fn list_params_injects_type_into_fields() {
        let q = ListParams::default()
            .fields(FieldsQuery::from(vec!["id".to_string(), "summary".into()]))
            .into_query();
        assert_eq!(q, vec![("fields", "$type,id,summary".to_string())]);
    }

    #[test]
    fn mutation_params_emits_bool_and_draft() {
        let q = MutationParams::default().mute(true).draft_id("draft-1").into_query();
        assert_eq!(
            q,
            vec![
                ("muteUpdateNotifications", "true".to_string()),
                ("draftId", "draft-1".to_string()),
            ]
        );
    }

    #[test]
    fn mutation_params_injects_type_into_fields() {
        let q = MutationParams::default()
            .mute(false)
            .fields(FieldsQuery::from(vec!["id".to_string(), "summary".into()]))
            .into_query();
        assert_eq!(
            q,
            vec![
                ("muteUpdateNotifications", "false".to_string()),
                ("fields", "$type,id,summary".to_string()),
            ]
        );
    }
}
