use app::jobs::CheckSite;
use laravel::queue;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_new_check_is_saved_and_queued(app: Application) {
    let queue = queue::fake();

    app.post("/checks")
        .form([("url", "https://example.com")])
        .await
        .assert_redirect();

    app.assert_database_has("site_checks", json!({ "url": "https://example.com" }))
        .await;
    queue.assert_pushed_where::<CheckSite>(|job| job.check.url == "https://example.com");
}

#[laravel::test]
async fn only_https_addresses_are_checked(app: Application) {
    let queue = queue::fake();

    app.post("/checks")
        .form([("url", "http://example.com")])
        .await
        .assert_invalid(&["url"]);

    app.assert_database_count("site_checks", 0).await;
    queue.assert_nothing_pushed();
}

#[laravel::test]
async fn the_page_lists_recent_checks(app: Application) {
    app.get("/checks")
        .await
        .assert_inertia()
        .component("SiteChecks/Index")
        .has("checks");
}
