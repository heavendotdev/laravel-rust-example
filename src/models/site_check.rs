use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct SiteCheck {
    pub id: u64,
    pub url: String,
    pub status_code: Option<i32>,
    pub response_ms: Option<i32>,
    pub error: Option<String>,
    pub checked_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
