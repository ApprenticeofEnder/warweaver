use loco_rs::Result;
use reqwest::{header, Client, ClientBuilder};
use std::sync::OnceLock;
use std::time::Duration;

/// Global HTTP client instance - similar to Rails' shared client pattern
static HTTP_CLIENT: OnceLock<Client> = OnceLock::new();
static SCRYFALL_HTTP_CLIENT: OnceLock<Client> = OnceLock::new();

static APP_USER_AGENT: &str = concat!(env!("CARGO_PKG_NAME"), "/", env!("CARGO_PKG_VERSION"));
static APP_SCRYFALL_USER_AGENT: &str = concat!(
    env!("CARGO_PKG_NAME"),
    "/",
    env!("CARGO_PKG_VERSION"),
    " (contact@robertbabaev.tech)"
);

/// HTTP Client factory with sensible defaults for your application
pub struct HttpClient;

impl HttpClient {
    /// Creates a new HTTP client with application-specific defaults
    /// This is similar to Rails' HTTP client configuration
    pub fn build(
        headers: Option<&header::HeaderMap>,
        timeout: u64,
        max_idle_per_host: usize,
    ) -> Result<Client> {
        let mut default_headers = header::HeaderMap::new();
        default_headers.insert(
            header::ACCEPT,
            header::HeaderValue::from_static("application/json"),
        );

        default_headers.insert(
            header::USER_AGENT,
            header::HeaderValue::from_static(APP_USER_AGENT),
        );

        let headers = match headers {
            Some(headers) => headers.clone(),
            None => default_headers,
        };
        let client = ClientBuilder::new()
            .default_headers(headers)
            .timeout(Duration::from_secs(timeout)) // 30, 60 for Scryfall
            .pool_max_idle_per_host(max_idle_per_host) // 10, 5 for Scryfall
            .pool_idle_timeout(Duration::from_secs(90))
            .build()
            .map_err(|e| loco_rs::Error::string(&format!("Failed to build HTTP client: {}", e)))?;

        Ok(client)
    }

    /// Get or create the shared HTTP client instance
    /// This follows the Rails singleton pattern for shared resources
    pub fn shared_http() -> &'static Client {
        HTTP_CLIENT.get_or_init(|| {
            let timeout = 30;
            let max_idle_per_host = 10;

            Self::build(None, timeout, max_idle_per_host).expect("Failed to initialize HTTP client")
        })
    }

    /// Get or create a shared Scryfall client instance
    pub fn shared_scryfall() -> &'static Client {
        SCRYFALL_HTTP_CLIENT.get_or_init(|| {
            let timeout = 60;
            let max_idle_per_host = 5;
            let mut headers = header::HeaderMap::new();

            headers.insert(
                header::ACCEPT,
                header::HeaderValue::from_static("application/json;q=0.9,*/*;q=0.8"),
            );

            headers.insert(
                header::USER_AGENT,
                header::HeaderValue::from_static(APP_SCRYFALL_USER_AGENT),
            );
            Self::build(Some(&headers), timeout, max_idle_per_host)
                .expect("Failed to initialize scryfall HTTP client")
        })
    }
}

/// Trait for services that need HTTP clients - similar to Rails modules
pub trait HttpClientAware {
    fn http_client(&self) -> &Client {
        HttpClient::shared_http()
    }

    fn scryfall_http_client(&self) -> &Client {
        HttpClient::shared_scryfall()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_shared_client_singleton() {
        let client1 = HttpClient::shared_http();
        let client2 = HttpClient::shared_http();

        // Should be the same instance
        assert!(std::ptr::eq(client1, client2));
    }

    #[test]
    fn test_build_client() {
        let timeout = 30;
        let max_idle_per_host = 10;
        let client = HttpClient::build(None, timeout, max_idle_per_host);
        assert!(client.is_ok());
    }
}
