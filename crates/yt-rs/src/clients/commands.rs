use crate::YoutrackClient;
use crate::constants::ENDPOINT_COMMANDS;
use reqwest::Method;
use serde::{Deserialize, Serialize};

/// Запрос POST /api/commands — применение YouTrack command language.
#[derive(Debug, Serialize)]
pub struct CommandListRequest {
    pub query: String,
    pub issues: Vec<CommandIssue>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comment: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub silent: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct CommandIssue {
    #[serde(rename = "idReadable")]
    pub id_readable: String,
}

impl CommandListRequest {
    pub fn new(query: impl Into<String>, issue_ids: Vec<String>) -> Self {
        Self {
            query: query.into(),
            issues: issue_ids.into_iter().map(|id| CommandIssue { id_readable: id }).collect(),
            comment: None,
            silent: None,
        }
    }
    pub fn comment(mut self, v: impl Into<String>) -> Self {
        self.comment = Some(v.into());
        self
    }
}

/// Минимальный ответ /api/commands (полная схема не нужна).
#[derive(Debug, Deserialize)]
pub struct CommandListResponse {
    pub id: Option<String>,
}

pub struct CommandsApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
}

impl<'a> CommandsApi<'a> {
    pub async fn apply(&self, req: &CommandListRequest) -> crate::Result<CommandListResponse> {
        self.internal
            .inner_send_with_serde::<(), _, CommandListResponse>(
                ENDPOINT_COMMANDS,
                Method::POST,
                None,
                Some(req),
            )
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_request_serializes_expected_shape() {
        let req = CommandListRequest::new("state Fixed", vec!["DEMO-1".into()]).comment("done");
        let v = serde_json::to_value(&req).unwrap();
        assert_eq!(v["query"], "state Fixed");
        assert_eq!(v["issues"][0]["idReadable"], "DEMO-1");
        assert_eq!(v["comment"], "done");
        assert!(v.get("silent").is_none()); // None пропускается
    }
}
