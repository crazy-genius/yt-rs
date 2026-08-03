use crate::FieldsQuery;

#[derive(Default)]
pub struct IssueSearchParams {
    query: Option<String>,
    custom_fields: Vec<String>,
    top: Option<i64>,
    skip: Option<i64>,
    fields: Option<FieldsQuery>,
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
        if let Some(v) = self.query {
            q.push(("query", v));
        }
        for cf in self.custom_fields {
            q.push(("customFields", cf));
        }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::FieldsQuery;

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
