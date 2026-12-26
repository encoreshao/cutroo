//! A project's video and cover, and the promo templates' samples, with byte ranges.

use super::{blocking, not_found, Config, Msg, Refusal};
use crate::creator::{templates, videos};
use axum::extract::{Path as Url, State};
use axum::http::{header, HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::sync::Arc;

/// A GET without `Range` larger than this is refused (players always send ranges).
const MAX_FULL_BYTES: u64 = 64 * 1024 * 1024;
/// The most one range answer carries; an open or larger range is cut to this.
const MAX_RANGE_BYTES: u64 = 8 * 1024 * 1024;

fn media_type(path: &Path) -> Option<&'static str> {
    match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
        "mp4" => Some("video/mp4"),
        "png" => Some("image/png"),
        "jpg" | "jpeg" => Some("image/jpeg"),
        _ => None,
    }
}

/// `bytes=a-b`, `bytes=a-` or `bytes=-n` of a `len`-byte file as an inclusive
/// `(start, end)`; anything else is `None`, answered with 416.
fn parse_range(header: &str, len: u64) -> Option<(u64, u64)> {
    let spec = header.trim().strip_prefix("bytes=")?;
    if spec.contains(',') || len == 0 {
        return None;
    }
    let (a, b) = spec.split_once('-')?;
    let (a, b) = (a.trim(), b.trim());
    if a.is_empty() {
        let n: u64 = b.parse().ok()?;
        return (n > 0).then(|| (len - n.min(len), len - 1));
    }
    let start: u64 = a.parse().ok()?;
    let end = if b.is_empty() {
        len - 1
    } else {
        b.parse::<u64>().ok()?.min(len - 1)
    };
    (start <= end).then_some((start, end))
}

fn serve(path: &Path, range: Option<&str>) -> Result<Response, Refusal> {
    let gone = || not_found("Not found");
    let kind = media_type(path).ok_or_else(gone)?;
    let mut file = std::fs::File::open(path).map_err(|_| gone())?;
    let len = file.metadata().map_err(|_| gone())?.len();
    let base = [
        (header::ACCEPT_RANGES, "bytes"),
        (header::CONTENT_TYPE, kind),
    ];
    let Some(range) = range else {
        if len > MAX_FULL_BYTES {
            return Err(Refusal(
                StatusCode::PAYLOAD_TOO_LARGE,
                Msg::new("This file is too large to send whole; request a byte range"),
            ));
        }
        let mut body = Vec::new();
        file.read_to_end(&mut body).map_err(|_| gone())?;
        return Ok((base, body).into_response());
    };
    let unsatisfied = || {
        let h = [(header::CONTENT_RANGE, format!("bytes */{len}"))];
        (StatusCode::RANGE_NOT_SATISFIABLE, h).into_response()
    };
    let Some((start, end)) = parse_range(range, len) else {
        return Ok(unsatisfied());
    };
    let end = end.min(start + MAX_RANGE_BYTES - 1);
    let mut body = Vec::new();
    file.seek(SeekFrom::Start(start)).map_err(|_| gone())?;
    file.take(end - start + 1)
        .read_to_end(&mut body)
        .map_err(|_| gone())?;
    // The file shrank after its length was taken.
    if body.is_empty() {
        return Ok(unsatisfied());
    }
    let sent = format!("bytes {start}-{}/{len}", start + body.len() as u64 - 1);
    Ok((
        StatusCode::PARTIAL_CONTENT,
        base,
        [(header::CONTENT_RANGE, sent)],
        body,
    )
        .into_response())
}

fn range_of(headers: &HeaderMap) -> Option<String> {
    let v = headers.get(header::RANGE)?;
    // An unreadable header is still a range request, and an invalid one.
    Some(v.to_str().unwrap_or("").to_string())
}

pub async fn video_file(
    State(cfg): State<Arc<Config>>,
    Url((slug, file)): Url<(String, String)>,
    headers: HeaderMap,
) -> Result<Response, Refusal> {
    let range = range_of(&headers);
    blocking(cfg, move |cfg| {
        let path = videos::project_file(&cfg.videos_root(), &slug, &file)
            .ok_or_else(|| not_found("Not found"))?;
        serve(&path, range.as_deref())
    })
    .await
}

pub async fn template_file(
    State(cfg): State<Arc<Config>>,
    Url((id, kind)): Url<(String, String)>,
    headers: HeaderMap,
) -> Result<Response, Refusal> {
    let range = range_of(&headers);
    blocking(cfg, move |cfg| {
        let path = templates::file(&cfg.engine_root(), &id, &kind)
            .ok_or_else(|| not_found("Not found"))?;
        serve(&path, range.as_deref())
    })
    .await
}
