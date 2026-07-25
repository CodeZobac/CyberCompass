use std::{path::PathBuf, time::Duration};

use aws_credential_types::Credentials;
use aws_sdk_s3::{presigning::PresigningConfig, Client};
use aws_types::region::Region;
use serde::Deserialize;
use tokio::io::AsyncReadExt;

use crate::ServerError;

#[derive(Clone)]
pub struct MediaStorage {
    client: Client,
    bucket: String,
}

#[derive(Debug)]
pub struct ProbedMedia {
    pub bytes: Vec<u8>,
    pub duration_ms: i32,
    pub width: Option<i32>,
    pub height: Option<i32>,
    pub codec: String,
}

#[derive(Deserialize)]
struct ProbeOutput {
    streams: Vec<ProbeStream>,
    format: ProbeFormat,
}

#[derive(Deserialize)]
struct ProbeStream {
    codec_name: Option<String>,
    width: Option<i32>,
    height: Option<i32>,
}

#[derive(Deserialize)]
struct ProbeFormat {
    duration: Option<String>,
}

impl MediaStorage {
    pub async fn from_env() -> Result<Self, ServerError> {
        let bucket = required("DEEPFAKE_MEDIA_BUCKET")?;
        let region = std::env::var("DEEPFAKE_MEDIA_REGION").unwrap_or_else(|_| "auto".into());
        let endpoint = std::env::var("DEEPFAKE_MEDIA_ENDPOINT").ok();
        let force_path_style = std::env::var("DEEPFAKE_MEDIA_FORCE_PATH_STYLE")
            .map(|value| value.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        let credentials = Credentials::new(
            required("AWS_ACCESS_KEY_ID")?,
            required("AWS_SECRET_ACCESS_KEY")?,
            std::env::var("AWS_SESSION_TOKEN").ok(),
            None,
            "deepfake-media-env",
        );
        let mut builder = aws_sdk_s3::config::Builder::new()
            .credentials_provider(credentials)
            .region(Region::new(region))
            .force_path_style(force_path_style);
        if let Some(endpoint) = endpoint {
            builder = builder.endpoint_url(endpoint);
        }
        let config = builder.build();
        Ok(Self {
            client: Client::from_conf(config),
            bucket,
        })
    }

    pub async fn presigned_put(
        &self,
        object_key: &str,
        mime_type: &str,
    ) -> Result<String, ServerError> {
        let config = PresigningConfig::expires_in(Duration::from_secs(600))
            .map_err(|error| ServerError::Internal(error.to_string()))?;
        self.client
            .put_object()
            .bucket(&self.bucket)
            .key(object_key)
            .content_type(mime_type)
            .presigned(config)
            .await
            .map(|request| request.uri().to_string())
            .map_err(|error| ServerError::ServiceUnavailable(error.to_string()))
    }

    pub async fn presigned_get(&self, object_key: &str) -> Result<String, ServerError> {
        let config = PresigningConfig::expires_in(Duration::from_secs(900))
            .map_err(|error| ServerError::Internal(error.to_string()))?;
        self.client
            .get_object()
            .bucket(&self.bucket)
            .key(object_key)
            .presigned(config)
            .await
            .map(|request| request.uri().to_string())
            .map_err(|error| ServerError::ServiceUnavailable(error.to_string()))
    }

    pub async fn probe(
        &self,
        object_key: &str,
        maximum_size: usize,
    ) -> Result<ProbedMedia, ServerError> {
        let response = self
            .client
            .get_object()
            .bucket(&self.bucket)
            .key(object_key)
            .send()
            .await
            .map_err(|error| ServerError::ServiceUnavailable(error.to_string()))?;
        let mut bytes = Vec::with_capacity(maximum_size.min(1024 * 1024));
        response
            .body
            .into_async_read()
            .take((maximum_size + 1) as u64)
            .read_to_end(&mut bytes)
            .await
            .map_err(|error| ServerError::ServiceUnavailable(error.to_string()))?;
        if bytes.len() > maximum_size {
            return Err(ServerError::BadRequest(
                "Uploaded media exceeds the allowed size".into(),
            ));
        }
        let path: PathBuf =
            std::env::temp_dir().join(format!("cybercompass-media-{}", uuid::Uuid::new_v4()));
        tokio::fs::write(&path, &bytes)
            .await
            .map_err(|error| ServerError::Internal(error.to_string()))?;
        let output = tokio::process::Command::new("ffprobe")
            .args([
                "-v",
                "error",
                "-show_streams",
                "-show_format",
                "-of",
                "json",
            ])
            .arg(&path)
            .output()
            .await;
        let _ = tokio::fs::remove_file(&path).await;
        let output =
            output.map_err(|_| ServerError::ServiceUnavailable("ffprobe is unavailable".into()))?;
        if !output.status.success() {
            return Err(ServerError::BadRequest(
                "Uploaded object is not valid media".into(),
            ));
        }
        let probe: ProbeOutput = serde_json::from_slice(&output.stdout)
            .map_err(|_| ServerError::BadRequest("Could not inspect uploaded media".into()))?;
        let stream = probe
            .streams
            .first()
            .ok_or_else(|| ServerError::BadRequest("Media has no streams".into()))?;
        let duration_ms = (probe
            .format
            .duration
            .as_deref()
            .unwrap_or("0")
            .parse::<f64>()
            .unwrap_or(0.0)
            * 1000.0)
            .round() as i32;
        Ok(ProbedMedia {
            bytes,
            duration_ms,
            width: stream.width,
            height: stream.height,
            codec: stream
                .codec_name
                .clone()
                .unwrap_or_else(|| "unknown".into()),
        })
    }

    pub async fn delete(&self, object_key: &str) {
        let _ = self
            .client
            .delete_object()
            .bucket(&self.bucket)
            .key(object_key)
            .send()
            .await;
    }
}

fn required(name: &str) -> Result<String, ServerError> {
    std::env::var(name)
        .map_err(|_| ServerError::ServiceUnavailable(format!("{name} is not configured")))
}
