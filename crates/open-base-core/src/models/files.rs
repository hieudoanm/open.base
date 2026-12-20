use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct Bucket {
    pub name: String,
    pub is_public: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Deserialize)]
pub struct CreateBucketRequest {
    pub name: String,
    #[serde(default)]
    pub is_public: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FileRecord {
    pub id: String,
    pub bucket: String,
    pub filename: String,
    pub mime_type: String,
    pub size: i64,
    /// Logical folder/path prefix such as `/avatars/`; metadata only — object
    /// identity remains the immutable file id.
    #[serde(default = "default_file_path")]
    pub path: String,
    /// Arbitrary caller-supplied JSON metadata.
    #[serde(default)]
    pub metadata: serde_json::Value,
    pub created_at: String,
    pub updated_at: String,
}

fn default_file_path() -> String {
    "/".into()
}

#[derive(Debug, Serialize)]
pub struct FilesPage {
    pub files: Vec<FileRecord>,
    pub total: i64,
    pub page: i64,
    pub per_page: i64,
    pub total_pages: i64,
}

#[derive(Debug, Deserialize)]
pub struct CreateUploadRequest {
    pub filename: String,
    #[serde(default)]
    pub mime_type: String,
    #[serde(default)]
    pub total_size: i64,
    #[serde(default = "default_file_path")]
    pub path: String,
    #[serde(default)]
    pub metadata: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UploadSession {
    pub id: String,
    pub user_id: String,
    pub bucket: String,
    pub filename: String,
    pub mime_type: String,
    pub total_size: i64,
    pub offset: i64,
    pub path: String,
    #[serde(default)]
    pub metadata: serde_json::Value,
    pub status: String,
    #[serde(default)]
    pub file_id: String,
    pub created_at: String,
    pub updated_at: String,
}
