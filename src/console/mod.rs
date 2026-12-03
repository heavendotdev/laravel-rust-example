mod inspire;

use laravel::prelude::*;
use laravel::schedule::{self, Schedule};

use crate::models::SiteCheck;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    // During a deploy the old and new versions both run for a moment, each with
    // its own scheduler (bin/heaven-web). on_one_runner takes a lock in the
    // database cache, so a task due in that minute still runs once.
    schedule
        .call(prune_site_checks)
        .name("prune-site-checks")
        .daily()
        .on_one_runner();
}

/// Delete checks older than a week, so the table stays small.
pub async fn prune_site_checks() -> laravel::Result<()> {
    let deleted = SiteCheck::query()
        .filter(SiteCheck::created_at.lt(laravel::now().minus(7.days())))
        .delete()
        .await?;
    tracing::info!(deleted, "Pruned old site checks");

    Ok(())
}
