use std::time::Instant;

use laravel::http::client;
use laravel::model::update;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};

use crate::models::SiteCheck;

#[derive(Queueable)]
pub struct CheckSite {
    pub check: SiteCheck,
}

#[job]
impl CheckSite {
    pub async fn handle(self) -> laravel::Result<()> {
        let mut check = self.check;
        let started = Instant::now();
        let result = client::get(&check.url).timeout(10.seconds()).await;
        let response_ms = started.elapsed().as_millis().min(i32::MAX as u128) as i32;

        match result {
            Ok(response) => {
                let status_code = i32::from(response.status().as_u16());
                update!(check {
                    status_code: Some(status_code),
                    response_ms: Some(response_ms),
                    checked_at: Some(laravel::now())
                })
                .await?;
            }
            Err(error) => {
                let error = error.to_string().chars().take(255).collect::<String>();
                update!(check {
                    error: Some(error),
                    response_ms: Some(response_ms),
                    checked_at: Some(laravel::now())
                })
                .await?;
            }
        }

        Ok(())
    }
}
