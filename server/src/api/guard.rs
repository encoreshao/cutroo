//! Who may talk to this server: only its own pages. Any web page the user has open can
//! send requests to 127.0.0.1, so listening locally is not enough.

use super::{Config, Msg, Refusal};
use axum::extract::{Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use std::sync::Arc;

const CSP: &str = "default-src 'self'; style-src 'self' 'unsafe-inline'; \
    img-src 'self' data: blob:; media-src 'self' blob:; object-src 'none'; base-uri 'none'; \
    form-action 'self'; frame-ancestors 'none'";

fn text(headers: &HeaderMap, name: impl header::AsHeaderName) -> Option<&str> {
    headers.get(name).and_then(|v| v.to_str().ok())
}

fn refusal(cfg: &Config, req: &Request) -> Option<&'static str> {
    let own = [
        format!("127.0.0.1:{}", cfg.port),
        format!("localhost:{}", cfg.port),
    ];
    let h = req.headers();
    // A name that was re-pointed at 127.0.0.1 still arrives with its own Host.
    if !text(h, header::HOST).is_some_and(|host| own.iter().any(|o| o == host)) {
        return Some("This address is not allowed");
    }
    if text(h, "sec-fetch-site") == Some("cross-site") && req.uri().path().starts_with("/api") {
        return Some("This request came from another site");
    }
    if matches!(*req.method(), Method::GET | Method::HEAD) {
        return None;
    }
    if let Some(origin) = h.get(header::ORIGIN) {
        let ok = origin.to_str().is_ok_and(|o| {
            cfg.dev_origin.as_deref() == Some(o)
                || own
                    .iter()
                    .any(|host| o.strip_prefix("http://") == Some(host))
        });
        if !ok {
            return Some("This request came from another site");
        }
    }
    if text(h, "x-cutroo-token") != Some(cfg.token.as_str()) {
        return Some("Reload the page and try again");
    }
    None
}

pub async fn check(State(cfg): State<Arc<Config>>, req: Request, next: Next) -> Response {
    let mut res = match refusal(&cfg, &req) {
        Some(why) => Refusal(StatusCode::FORBIDDEN, Msg::new(why)).into_response(),
        None => next.run(req).await,
    };
    let h = res.headers_mut();
    h.insert(
        "x-content-type-options",
        HeaderValue::from_static("nosniff"),
    );
    h.insert("referrer-policy", HeaderValue::from_static("no-referrer"));
    h.insert("content-security-policy", HeaderValue::from_static(CSP));
    h.entry(header::CACHE_CONTROL)
        .or_insert(HeaderValue::from_static("no-store"));
    res
}
