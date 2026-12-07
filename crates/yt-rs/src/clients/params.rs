//! Request-shaping types shared by every resource client.

use crate::FieldsQuery;

/// Query for an endpoint whose only parameter is `fields`, in the same
/// `Vec<(name, value)>` shape the params builders produce.
pub(crate) fn fields_query(fields: Option<FieldsQuery>) -> Vec<(&'static str, String)> {
    fields.map(|f| vec![("fields", f.to_field_value())]).unwrap_or_default()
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
            q.push(("fields", f.to_field_value()));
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
            q.push(("fields", f.to_field_value()));
        }
        q
    }
}

/// One file of a multipart attachment upload.
pub struct AttachmentUpload {
    pub file_name: String,
    pub bytes: Vec<u8>,
}

#[derive(Default)]
pub struct ActivityParams {
    categories: Vec<String>,
    issue_query: Option<String>,
    reverse: Option<bool>,
    start: Option<i64>,
    end: Option<i64>,
    author: Option<String>,
    page: ListParams,
}
impl ActivityParams {
    pub fn category(mut self, v: impl Into<String>) -> Self {
        self.categories.push(v.into());
        self
    }
    /// Restricts the result to activities on issues matching a YouTrack search
    /// query. Only the global `activities_api()` honours it; the issue-scoped
    /// one is already narrowed to a single issue and ignores it.
    pub fn issue_query(mut self, v: impl Into<String>) -> Self {
        self.issue_query = Some(v.into());
        self
    }
    pub fn reverse(mut self, v: bool) -> Self {
        self.reverse = Some(v);
        self
    }
    pub fn start(mut self, v: i64) -> Self {
        self.start = Some(v);
        self
    }
    pub fn end(mut self, v: i64) -> Self {
        self.end = Some(v);
        self
    }
    pub fn author(mut self, v: impl Into<String>) -> Self {
        self.author = Some(v.into());
        self
    }
    pub fn top(mut self, v: i64) -> Self {
        self.page = self.page.top(v);
        self
    }
    pub fn skip(mut self, v: i64) -> Self {
        self.page = self.page.skip(v);
        self
    }
    pub fn fields(mut self, v: FieldsQuery) -> Self {
        self.page = self.page.fields(v);
        self
    }
    pub(crate) fn into_query(self) -> Vec<(&'static str, String)> {
        let mut q = Vec::new();
        for c in self.categories {
            q.push(("categories", c));
        }
        if let Some(iq) = self.issue_query {
            q.push(("issueQuery", iq));
        }
        if let Some(r) = self.reverse {
            q.push(("reverse", r.to_string()));
        }
        if let Some(s) = self.start {
            q.push(("start", s.to_string()));
        }
        if let Some(e) = self.end {
            q.push(("end", e.to_string()));
        }
        if let Some(a) = self.author {
            q.push(("author", a));
        }
        q.extend(self.page.into_query());
        q
    }
}

#[derive(Default)]
pub struct ActivityPageParams {
    categories: Vec<String>,
    issue_query: Option<String>,
    reverse: Option<bool>,
    start: Option<i64>,
    end: Option<i64>,
    author: Option<String>,
    cursor: Option<String>,
    activity_id: Option<String>,
    fields: Option<FieldsQuery>,
}
impl ActivityPageParams {
    pub fn category(mut self, v: impl Into<String>) -> Self {
        self.categories.push(v.into());
        self
    }
    /// Restricts the result to activities on issues matching a YouTrack search
    /// query. Only the global `activities_api()` honours it; the issue-scoped
    /// one is already narrowed to a single issue and ignores it.
    pub fn issue_query(mut self, v: impl Into<String>) -> Self {
        self.issue_query = Some(v.into());
        self
    }
    pub fn reverse(mut self, v: bool) -> Self {
        self.reverse = Some(v);
        self
    }
    pub fn start(mut self, v: i64) -> Self {
        self.start = Some(v);
        self
    }
    pub fn end(mut self, v: i64) -> Self {
        self.end = Some(v);
        self
    }
    pub fn author(mut self, v: impl Into<String>) -> Self {
        self.author = Some(v.into());
        self
    }
    pub fn cursor(mut self, v: impl Into<String>) -> Self {
        self.cursor = Some(v.into());
        self
    }
    pub fn activity_id(mut self, v: impl Into<String>) -> Self {
        self.activity_id = Some(v.into());
        self
    }
    pub fn fields(mut self, v: FieldsQuery) -> Self {
        self.fields = Some(v);
        self
    }
    pub(crate) fn into_query(self) -> Vec<(&'static str, String)> {
        let mut q = Vec::new();
        for c in self.categories {
            q.push(("categories", c));
        }
        if let Some(iq) = self.issue_query {
            q.push(("issueQuery", iq));
        }
        if let Some(r) = self.reverse {
            q.push(("reverse", r.to_string()));
        }
        if let Some(s) = self.start {
            q.push(("start", s.to_string()));
        }
        if let Some(e) = self.end {
            q.push(("end", e.to_string()));
        }
        if let Some(a) = self.author {
            q.push(("author", a));
        }
        if let Some(c) = self.cursor {
            q.push(("cursor", c));
        }
        if let Some(a) = self.activity_id {
            q.push(("activityId", a));
        }
        if let Some(f) = self.fields {
            q.push(("fields", f.to_field_value()));
        }
        q
    }
}

#[derive(Default)]
pub struct IssueSearchParams {
    query: Option<String>,
    custom_fields: Vec<String>,
    page: ListParams,
}
impl IssueSearchParams {
    pub fn query(mut self, v: impl Into<String>) -> Self {
        self.query = Some(v.into());
        self
    }
    pub fn custom_field(mut self, v: impl Into<String>) -> Self {
        self.custom_fields.push(v.into());
        self
    }
    pub fn top(mut self, v: i64) -> Self {
        self.page = self.page.top(v);
        self
    }
    pub fn skip(mut self, v: i64) -> Self {
        self.page = self.page.skip(v);
        self
    }
    pub fn fields(mut self, v: FieldsQuery) -> Self {
        self.page = self.page.fields(v);
        self
    }
    pub(crate) fn into_query(self) -> Vec<(&'static str, String)> {
        let mut q = Vec::new();
        if let Some(v) = self.query {
            q.push(("query", v));
        }
        for cf in self.custom_fields {
            q.push(("customFields", cf));
        }
        q.extend(self.page.into_query());
        q
    }
}

/// Listing issues under a parent that already scopes them (a project, a tag).
/// Same as [`ListParams`] plus the repeatable `customFields` selector — there is
/// no `query` here, the parent is the filter.
#[derive(Default)]
pub struct IssueListParams {
    custom_fields: Vec<String>,
    page: ListParams,
}
impl IssueListParams {
    pub fn custom_field(mut self, v: impl Into<String>) -> Self {
        self.custom_fields.push(v.into());
        self
    }
    pub fn top(mut self, v: i64) -> Self {
        self.page = self.page.top(v);
        self
    }
    pub fn skip(mut self, v: i64) -> Self {
        self.page = self.page.skip(v);
        self
    }
    pub fn fields(mut self, v: FieldsQuery) -> Self {
        self.page = self.page.fields(v);
        self
    }
    pub(crate) fn into_query(self) -> Vec<(&'static str, String)> {
        let mut q = Vec::new();
        for cf in self.custom_fields {
            q.push(("customFields", cf));
        }
        q.extend(self.page.into_query());
        q
    }
}

/// Filters for the instance-wide work item report (`GET /workItems`). Every
/// timestamp is milliseconds since the epoch, matching the model fields.
#[derive(Default)]
pub struct WorkItemSearchParams {
    query: Option<String>,
    start_date: Option<String>,
    end_date: Option<String>,
    start: Option<i64>,
    end: Option<i64>,
    created_start: Option<i64>,
    created_end: Option<i64>,
    updated_start: Option<i64>,
    updated_end: Option<i64>,
    authors: Vec<String>,
    creators: Vec<String>,
    page: ListParams,
}
impl WorkItemSearchParams {
    pub fn query(mut self, v: impl Into<String>) -> Self {
        self.query = Some(v.into());
        self
    }
    /// `YYYY-MM-DD`, inclusive.
    pub fn start_date(mut self, v: impl Into<String>) -> Self {
        self.start_date = Some(v.into());
        self
    }
    /// `YYYY-MM-DD`, inclusive.
    pub fn end_date(mut self, v: impl Into<String>) -> Self {
        self.end_date = Some(v.into());
        self
    }
    pub fn start(mut self, v: i64) -> Self {
        self.start = Some(v);
        self
    }
    pub fn end(mut self, v: i64) -> Self {
        self.end = Some(v);
        self
    }
    pub fn created_between(mut self, from: i64, to: i64) -> Self {
        self.created_start = Some(from);
        self.created_end = Some(to);
        self
    }
    pub fn updated_between(mut self, from: i64, to: i64) -> Self {
        self.updated_start = Some(from);
        self.updated_end = Some(to);
        self
    }
    /// Who logged the time. Repeatable.
    pub fn author(mut self, v: impl Into<String>) -> Self {
        self.authors.push(v.into());
        self
    }
    /// Who created the record, which is not always the author. Repeatable.
    pub fn creator(mut self, v: impl Into<String>) -> Self {
        self.creators.push(v.into());
        self
    }
    pub fn top(mut self, v: i64) -> Self {
        self.page = self.page.top(v);
        self
    }
    pub fn skip(mut self, v: i64) -> Self {
        self.page = self.page.skip(v);
        self
    }
    pub fn fields(mut self, v: FieldsQuery) -> Self {
        self.page = self.page.fields(v);
        self
    }
    pub(crate) fn into_query(self) -> Vec<(&'static str, String)> {
        let mut q = Vec::new();
        if let Some(v) = self.query {
            q.push(("query", v));
        }
        if let Some(v) = self.start_date {
            q.push(("startDate", v));
        }
        if let Some(v) = self.end_date {
            q.push(("endDate", v));
        }
        for (name, value) in [
            ("start", self.start),
            ("end", self.end),
            ("createdStart", self.created_start),
            ("createdEnd", self.created_end),
            ("updatedStart", self.updated_start),
            ("updatedEnd", self.updated_end),
        ] {
            if let Some(v) = value {
                q.push((name, v.to_string()));
            }
        }
        for a in self.authors {
            q.push(("author", a));
        }
        for c in self.creators {
            q.push(("creator", c));
        }
        q.extend(self.page.into_query());
        q
    }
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

    #[test]
    fn activity_params_repeats_categories() {
        let q = ActivityParams::default()
            .category("CommentsCategory")
            .category("IssueCreatedCategory")
            .reverse(true)
            .into_query();
        assert_eq!(
            q,
            vec![
                ("categories", "CommentsCategory".to_string()),
                ("categories", "IssueCreatedCategory".to_string()),
                ("reverse", "true".to_string()),
            ]
        );
    }

    #[test]
    fn activity_page_params_emits_cursor() {
        let q = ActivityPageParams::default().cursor("abc").activity_id("2-3").into_query();
        assert_eq!(q, vec![("cursor", "abc".to_string()), ("activityId", "2-3".to_string()),]);
    }

    #[test]
    fn search_params_repeats_custom_fields() {
        let q = IssueSearchParams::default()
            .query("state: Open")
            .custom_field("Priority")
            .custom_field("Type")
            .top(50)
            .into_query();
        assert_eq!(
            q,
            vec![
                ("query", "state: Open".to_string()),
                ("customFields", "Priority".to_string()),
                ("customFields", "Type".to_string()),
                ("$top", "50".to_string()),
            ]
        );
    }

    #[test]
    fn search_params_full_call_shape() {
        let q = IssueSearchParams::default()
            .query("for: me #Unresolved")
            .top(20)
            .skip(40)
            .fields(FieldsQuery::from(vec!["id".to_string(), "summary".into()]))
            .into_query();
        assert_eq!(
            q,
            vec![
                ("query", "for: me #Unresolved".to_string()),
                ("$top", "20".to_string()),
                ("$skip", "40".to_string()),
                ("fields", "$type,id,summary".to_string()),
            ]
        );
    }
}
