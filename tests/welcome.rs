use laravel::testing::prelude::*;

#[laravel::test]
async fn the_welcome_page_renders(app: Application) {
    app.get("/").await.assert_ok();
}

#[laravel::test]
async fn the_greeting_route_returns_hello_world(app: Application) {
    app.get("/greeting").await.assert_ok().assert_see("Hello World");
}
