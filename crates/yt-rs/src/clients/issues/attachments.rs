use crate::clients::esc;
use crate::clients::params::{AttachmentUpload, ListParams, MutationParams};
use crate::constants::ENDPOINT_ISSUES;
use crate::{FieldsQuery, IssueAttachment, YoutrackClient};
use reqwest::multipart::{Form, Part};

pub struct AttachmentsApi<'a> {
    pub(crate) internal: &'a YoutrackClient,
    pub(crate) issue_id: &'a str,
}
impl<'a> AttachmentsApi<'a> {
    fn base(&self) -> String {
        format!("{}/{}/attachments", ENDPOINT_ISSUES, esc(self.issue_id))
    }

    pub async fn list(&self, params: ListParams) -> crate::Result<Vec<IssueAttachment>> {
        let query = params.into_query();
        self.internal.get(self.base().as_str(), Some(&query)).await
    }

    pub async fn get(
        &self,
        attachment_id: &str,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<IssueAttachment> {
        self.internal
            .get(
                format!("{}/{attachment_id}", self.base(), attachment_id = esc(attachment_id))
                    .as_str(),
                fields.as_ref(),
            )
            .await
    }

    pub async fn create(
        &self,
        files: Vec<AttachmentUpload>,
        params: MutationParams,
    ) -> crate::Result<Vec<IssueAttachment>> {
        let query = params.into_query();
        let mut form = Form::new();
        for file in files {
            let part = Part::bytes(file.bytes).file_name(file.file_name.clone());
            form = form.part(file.file_name, part);
        }
        self.internal
            .inner_send_multipart::<Vec<IssueAttachment>>(self.base().as_str(), &query, form)
            .await
    }

    pub async fn update(
        &self,
        attachment_id: &str,
        attachment: &IssueAttachment,
        fields: Option<FieldsQuery>,
    ) -> crate::Result<IssueAttachment> {
        self.internal
            .post(
                format!("{}/{attachment_id}", self.base(), attachment_id = esc(attachment_id))
                    .as_str(),
                fields.as_ref(),
                attachment,
            )
            .await
    }

    pub async fn delete(&self, attachment_id: &str) -> crate::Result<()> {
        self.internal
            .delete(
                format!("{}/{attachment_id}", self.base(), attachment_id = esc(attachment_id))
                    .as_str(),
            )
            .await
    }
}
