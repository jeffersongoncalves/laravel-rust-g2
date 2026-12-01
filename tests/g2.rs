use laravel::Application;
use laravel::config::Env;
use laravel::http::client;
use laravel_rust_g2::{G2, G2Config, G2Error, G2ServiceProvider, Page};
use serde_json::json;

fn g2() -> G2 {
    G2::new(G2Config {
        token: "tok".into(),
        ..G2Config::default()
    })
}

fn app() -> Application {
    Application::configure()
        .replace_env(Env::default())
        .create()
}

#[tokio::test]
async fn sends_json_api_headers_and_filters() {
    app()
        .scope(async || {
            let http = client::fake().with("*", json!({ "data": [] }));
            let g2 = g2();

            g2.reviews(Some("p1"), None, Page::default()).await.unwrap();
            g2.product("p1").await.unwrap();

            let sent = http.sent();
            let url = sent[0].url();
            assert!(url.starts_with("https://data.g2.com/api/v1/survey-responses?"));
            assert!(url.contains("filter%5Bproduct_id%5D=p1"));
            assert!(!url.contains("state"));
            assert!(url.contains("page%5Bsize%5D=25"));
            assert_eq!(sent[0].header("authorization"), Some("Token token=tok"));
            assert_eq!(sent[0].header("accept"), Some("application/vnd.api+json"));
            assert_eq!(sent[1].url(), "https://data.g2.com/api/v1/products/p1");
        })
        .await;
}

#[tokio::test]
async fn json_api_error_detail() {
    app()
        .scope(async || {
            let _http = client::fake().with(
                "*",
                client::response().status(401).json(
                    json!({ "errors": [{ "title": "Unauthorized", "detail": "Bad token" }] }),
                ),
            );
            let Err(G2Error::Api { status, message }) = g2().report("r1").await else {
                panic!("expected an API error");
            };
            assert_eq!((status, message.as_str()), (401, "Bad token"));
        })
        .await;
}

#[tokio::test]
async fn provider_registers_the_client() {
    let mut env = Env::default();
    env.set(vec![("G2_API_TOKEN".into(), "env_tok".into())]);
    let app = Application::configure()
        .replace_env(env)
        .with_providers(|providers| {
            providers.add(G2ServiceProvider);
        })
        .create();
    app.scope(async || {
        let http = client::fake().with("*", json!({}));
        let g2 = laravel::container::resolve::<G2>().await.unwrap();
        g2.reports(Page::default()).await.unwrap();
        assert_eq!(
            http.sent()[0].header("authorization"),
            Some("Token token=env_tok")
        );
    })
    .await;
}
