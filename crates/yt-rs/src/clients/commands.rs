use crate::clients::params::MutationParams;
use crate::constants::ENDPOINT_COMMANDS;
use crate::{CommandList, FieldsQuery, Issue, YoutrackClient};

/// The usual shape of a command request: apply `query` to issues named by their
/// readable ids (`DEMO-1`). Set `comment`, `silent` or `run_as` on the result to
/// reach the rest of the request.
pub fn command_for(query: impl Into<String>, issue_ids: Vec<String>) -> CommandList {
    CommandList {
        query: Some(query.into()),
        issues: Some(
            issue_ids
                .into_iter()
                .map(|id| Issue { id_readable: Some(id), ..Default::default() })
                .collect(),
        ),
        ..Default::default()
    }
}

pub struct CommandsApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
}

impl<'a> CommandsApi<'a> {
    pub async fn apply(
        &self,
        command: &CommandList,
        params: MutationParams,
    ) -> crate::Result<CommandList> {
        let query = params.into_query();
        self.internal.post(ENDPOINT_COMMANDS, Some(&query), command).await
    }

    /// Command completion: echoes the request back with `commands` parsed and
    /// `suggestions` filled in for the `caret` position.
    pub async fn assist(
        &self,
        command: &CommandList,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<CommandList> {
        self.internal
            .post(format!("{ENDPOINT_COMMANDS}/assist").as_str(), fields.as_ref(), command)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_for_targets_issues_by_readable_id() {
        let mut cmd = command_for("state Fixed", vec!["DEMO-1".into(), "DEMO-2".into()]);
        cmd.comment = Some("done".into());

        let v = serde_json::to_value(&cmd).unwrap();
        assert_eq!(v["query"], "state Fixed");
        assert_eq!(v["issues"][0]["idReadable"], "DEMO-1");
        assert_eq!(v["issues"][1]["idReadable"], "DEMO-2");
        assert_eq!(v["comment"], "done");
        assert!(v.get("silent").is_none(), "unset fields must stay off the wire");
    }
}
