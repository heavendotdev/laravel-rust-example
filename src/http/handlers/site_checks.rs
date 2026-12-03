use laravel::inertia::{self, Page, props};
use laravel::model::create;
use laravel::prelude::*;

use crate::jobs::CheckSite;
use crate::models::SiteCheck;

#[laravel::input(fills = SiteCheck)]
#[validate(anyone)]
pub struct NewSiteCheck {
    #[validate(required, url("https"), max_length(255))]
    pub url: String,
}

pub async fn index() -> laravel::Result<Page> {
    let checks = SiteCheck::query()
        .order_by(SiteCheck::id.desc())
        .limit(20)
        .get()
        .await?;

    Ok(inertia::render("SiteChecks/Index", props! { checks }))
}

pub async fn store(Valid(input): Valid<NewSiteCheck>) -> laravel::Result<Redirect> {
    let check = create!(SiteCheck { ..input }).await?;

    CheckSite { check }.dispatch().await?;

    Ok(redirect!(index))
}
