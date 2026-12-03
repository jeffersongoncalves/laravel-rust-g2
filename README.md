![Laravel Rust G2](banners/laravel-rust-g2.png)

# Laravel Rust G2

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-g2?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-g2/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-g2/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-g2/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-g2?style=flat-square)](LICENSE.md)

[G2](https://www.g2.com) Data API client for [Laravel for Rust](https://laravel.com/rust): reviews (survey responses), products, reports, competitor comparisons, categories and buyer-intent tracking events. Built on the framework's HTTP client — `laravel::http::client::fake()` works in your tests.

Rust port of [jeffersongoncalves/laravel-g2](https://github.com/jeffersongoncalves/laravel-g2).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-g2 = { git = "https://github.com/jeffersongoncalves/laravel-rust-g2" }
```

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(laravel_rust_g2::G2ServiceProvider);
    })
```

## Configuration

| Env | Default | Meaning |
|---|---|---|
| `G2_API_TOKEN` | — | Sent as `Authorization: Token token=…` |
| `G2_BASE_URL` | `https://data.g2.com/api/v1` | |

## Usage

```rust
use laravel::container::Inject;
use laravel_rust_g2::{G2, G2Error, Page};

async fn example(g2: Inject<G2>) -> Result<(), G2Error> {
    g2.reviews(Some("prod_1"), Some("published"), Page::default()).await?;
    g2.review("rev_1").await?;
    g2.products(Some("Acme"), Page { number: 2, size: 50 }).await?;
    g2.competitors("prod_1", Page::default()).await?;
    g2.categories(None, Page::default()).await?;
    g2.reports(Page::default()).await?;
    g2.visitors(Some("2026-11-01"), Some("2026-11-30"), Page::default()).await?;
    Ok(())
}
```

`None` filters are left out of the query. Every call returns the JSON:API document as `serde_json::Value`; `G2Error` is `Api { status, message }` (from `errors[0].detail`/`title`) or `Http`.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
