use std::env;
use std::process::Command;

use edtech_multipart_cutover::ServiceError;

const BASE_URL: &str = "https://api.infrai.cc";
// The public capability used here is storage.multipart.create.

pub struct InfraiClient {
    api_key: String,
}

impl InfraiClient {
    pub fn from_environment() -> Result<Self, ServiceError> {
        let api_key = env::var("INFRAI_API_KEY")
            .map_err(|_| ServiceError::Transport("INFRAI_API_KEY is required".into()))?;
        Ok(Self { api_key })
    }

    fn call(
        &self,
        method: &str,
        path: &str,
        body: &str,
        request_id: &str,
    ) -> Result<String, ServiceError> {
        let output = Command::new("curl")
            .args([
                "--silent",
                "--show-error",
                "--fail-with-body",
                "-X",
                method,
                "-H",
            ])
            .arg(format!("Authorization: Bearer {}", self.api_key))
            .args(["-H", "Content-Type: application/json", "-H"])
            .arg(format!("Idempotency-Key: {request_id}"))
            .args(["--data", body, &format!("{BASE_URL}{path}")])
            .output()
            .map_err(|e| ServiceError::Transport(e.to_string()))?;
        let text = String::from_utf8_lossy(&output.stdout).to_string();
        if !output.status.success() {
            return Err(ServiceError::UploadRejected(
                String::from_utf8_lossy(&output.stderr).to_string(),
            ));
        }
        if !text.contains("\"ok\":true") {
            return Err(ServiceError::UploadRejected(text));
        }
        Ok(text)
    }

    pub fn create_bucket(&self, name: &str) -> Result<String, ServiceError> {
        self.call(
            "POST",
            "/v1/storage/bucket/create",
            &format!("{{\"name\":\"{name}\"}}"),
            "course-bucket-create",
        )
    }

    pub fn create_upload(
        &self,
        bucket: &str,
        key: &str,
        content_type: &str,
    ) -> Result<String, ServiceError> {
        self.call("POST", &format!("/v1/storage/multipart/create/{bucket}"), &format!("{{\"key\":\"{key}\",\"content_type\":\"{content_type}\",\"idempotency_key\":\"{key}-create\"}}"), "multipart-create")
    }

    pub fn presign_part(
        &self,
        upload_id: &str,
        part_number: usize,
    ) -> Result<String, ServiceError> {
        self.call("POST", &format!("/v1/storage/multipart/presign_part/{upload_id}/{part_number}"), &format!("{{\"upload_id\":\"{upload_id}\",\"part_number\":{part_number},\"idempotency_key\":\"{upload_id}-{part_number}\"}}"), "multipart-presign-part")
    }

    pub fn complete_upload(&self, upload_id: &str, parts: &str) -> Result<String, ServiceError> {
        self.call(
            "POST",
            &format!("/v1/storage/multipart/complete/{upload_id}"),
            &format!("{{\"parts\":{parts},\"idempotency_key\":\"{upload_id}-complete\"}}"),
            "multipart-complete",
        )
    }

    pub fn delete_object(&self, bucket: &str, key: &str) -> Result<String, ServiceError> {
        self.call(
            "DELETE",
            &format!("/v1/storage/object/delete/{bucket}/{key}"),
            "{}",
            "course-object-delete",
        )
    }

    pub fn delete_bucket(&self, bucket: &str) -> Result<String, ServiceError> {
        self.call(
            "DELETE",
            &format!("/v1/storage/bucket/delete/{bucket}"),
            "{}",
            "course-bucket-delete",
        )
    }

    pub fn abort_upload(&self, upload_id: &str) -> Result<String, ServiceError> {
        self.call(
            "DELETE",
            &format!("/v1/storage/multipart/abort/{upload_id}"),
            "{}",
            "multipart-abort",
        )
    }

    pub fn upload_part(&self, url: &str, bytes: &[u8]) -> Result<String, ServiceError> {
        let output = Command::new("curl")
            .args([
                "--silent",
                "--show-error",
                "--fail-with-body",
                "--include",
                "-X",
                "PUT",
                "--data-binary",
                "@-",
            ])
            .arg(url)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .and_then(|mut child| {
                use std::io::Write;
                child.stdin.take().unwrap().write_all(bytes)?;
                child.wait_with_output()
            })
            .map_err(|e| ServiceError::Transport(e.to_string()))?;
        if !output.status.success() {
            return Err(ServiceError::UploadRejected(
                String::from_utf8_lossy(&output.stderr).to_string(),
            ));
        }
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    pub fn value(response: &str, name: &str) -> Result<String, ServiceError> {
        fn find(value: &serde_json::Value, name: &str) -> Option<String> {
            match value {
                serde_json::Value::Object(map) => map.iter().find_map(|(key, value)| {
                    if key == name {
                        value.as_str().map(str::to_owned)
                    } else {
                        find(value, name)
                    }
                }),
                serde_json::Value::Array(values) => {
                    values.iter().find_map(|value| find(value, name))
                }
                _ => None,
            }
        }
        let value: serde_json::Value = serde_json::from_str(response)
            .map_err(|e| ServiceError::UploadRejected(e.to_string()))?;
        find(&value, name)
            .ok_or_else(|| ServiceError::UploadRejected(format!("response is missing {name}")))
    }
}
