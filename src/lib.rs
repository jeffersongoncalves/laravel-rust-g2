//! G2 Data API client for Laravel for Rust: reviews (survey responses), products, reports,
//! competitor comparisons, categories and buyer-intent tracking events. JSON:API, read-only.

use std::fmt;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::client::{self, PendingRequest};
use serde_json::{Map, Value, json};

const JSON_API: &str = "application/vnd.api+json";

/// Package config, read from `G2_*` env vars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct G2Config {
    /// `G2_API_TOKEN`.
    pub token: String,
    /// `G2_BASE_URL`, default `https://data.g2.com/api/v1`.
    pub base_url: String,
}

impl Default for G2Config {
    fn default() -> Self {
        Self {
            token: String::new(),
            base_url: "https://data.g2.com/api/v1".into(),
        }
    }
}

/// A failed call: a non-2xx answer or a transport failure.
#[derive(Debug)]
pub enum G2Error {
    Api { status: u16, message: String },
    Http(client::Error),
}

impl fmt::Display for G2Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Api { status, message } => write!(f, "G2 API error ({status}): {message}"),
            Self::Http(error) => write!(f, "G2 request failed: {error}"),
        }
    }
}

impl std::error::Error for G2Error {}

pub type Result<T> = std::result::Result<T, G2Error>;

/// JSON:API pagination: `page[number]` / `page[size]`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Page {
    pub number: u32,
    pub size: u32,
}

impl Default for Page {
    fn default() -> Self {
        Self {
            number: 1,
            size: 25,
        }
    }
}

/// Build a query from `filter[...]` pairs (unset ones dropped) plus pagination.
fn query(filters: &[(&str, Option<&str>)], page: Page) -> Map<String, Value> {
    let mut map: Map<String, Value> = filters
        .iter()
        .filter_map(|(key, value)| value.map(|v| (format!("filter[{key}]"), json!(v))))
        .collect();
    map.insert("page[size]".into(), json!(page.size));
    map.insert("page[number]".into(), json!(page.number));
    map
}

/// G2 client.
#[derive(Debug, Clone, Default)]
pub struct G2 {
    config: G2Config,
}

#[allow(clippy::missing_errors_doc)]
impl G2 {
    #[must_use]
    pub fn new(config: G2Config) -> Self {
        Self { config }
    }

    pub async fn get(&self, uri: &str, query: Map<String, Value>) -> Result<Value> {
        let request = PendingRequest::new()
            .base_url(self.config.base_url.trim_end_matches('/'))
            .header(
                "Authorization",
                format!("Token token={}", self.config.token),
            )
            .header("Content-Type", JSON_API)
            .header("Accept", JSON_API)
            .get(uri);
        let request = if query.is_empty() {
            request
        } else {
            request.query(query)
        };
        let response = request.send().await.map_err(G2Error::Http)?;
        let body: Value = response.json().unwrap_or(Value::Null);
        if response.failed() {
            let error = &body["errors"][0];
            let message = error["detail"]
                .as_str()
                .or_else(|| error["title"].as_str())
                .map(str::to_owned)
                .or_else(|| Some(response.text().into_owned()).filter(|t| !t.is_empty()))
                .unwrap_or_else(|| {
                    format!(
                        "G2 API request failed with status {}.",
                        response.status().as_u16()
                    )
                });
            return Err(G2Error::Api {
                status: response.status().as_u16(),
                message,
            });
        }
        Ok(if body.is_null() { json!({}) } else { body })
    }

    /// Reviews: `list(product_id, state, page)`.
    pub async fn reviews(
        &self,
        product_id: Option<&str>,
        state: Option<&str>,
        page: Page,
    ) -> Result<Value> {
        let q = query(&[("product_id", product_id), ("state", state)], page);
        self.get("/survey-responses", q).await
    }

    pub async fn review(&self, id: &str) -> Result<Value> {
        self.get(&format!("/survey-responses/{id}"), Map::new())
            .await
    }

    pub async fn products(&self, name: Option<&str>, page: Page) -> Result<Value> {
        self.get("/products", query(&[("name", name)], page)).await
    }

    pub async fn product(&self, id: &str) -> Result<Value> {
        self.get(&format!("/products/{id}"), Map::new()).await
    }

    pub async fn reports(&self, page: Page) -> Result<Value> {
        self.get("/reports", query(&[], page)).await
    }

    pub async fn report(&self, id: &str) -> Result<Value> {
        self.get(&format!("/reports/{id}"), Map::new()).await
    }

    /// Competitor comparisons for one product.
    pub async fn competitors(&self, product_id: &str, page: Page) -> Result<Value> {
        let q = query(&[("product_id", Some(product_id))], page);
        self.get("/competitor-comparisons", q).await
    }

    pub async fn categories(&self, name: Option<&str>, page: Page) -> Result<Value> {
        self.get("/categories", query(&[("name", name)], page))
            .await
    }

    pub async fn category(&self, id: &str) -> Result<Value> {
        self.get(&format!("/categories/{id}"), Map::new()).await
    }

    /// Buyer-intent tracking events between two dates (`YYYY-MM-DD`).
    pub async fn visitors(
        &self,
        start_date: Option<&str>,
        end_date: Option<&str>,
        page: Page,
    ) -> Result<Value> {
        let q = query(&[("start_date", start_date), ("end_date", end_date)], page);
        self.get("/tracking-events", q).await
    }
}

/// Reads `G2_*` env vars and registers a shared [`G2`] client.
pub struct G2ServiceProvider;

impl ServiceProvider for G2ServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(G2Config {
            token: env.get("G2_API_TOKEN").unwrap_or_default(),
            base_url: env
                .get("G2_BASE_URL")
                .unwrap_or_else(|| G2Config::default().base_url),
        });
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<G2Config>().clone();
        app.instance(G2::new(config));
    }
}
