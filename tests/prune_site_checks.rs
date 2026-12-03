use app::console::prune_site_checks;
use app::models::SiteCheck;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn checks_older_than_a_week_are_deleted(app: Application) -> laravel::Result<()> {
    let old = create!(SiteCheck {
        url: "https://old.example.com"
    })
    .await?;
    app.travel(8.days());
    let recent = create!(SiteCheck {
        url: "https://new.example.com"
    })
    .await?;

    prune_site_checks().await?;

    app.assert_model_missing(&old).await;
    app.assert_model_exists(&recent).await;

    Ok(())
}
