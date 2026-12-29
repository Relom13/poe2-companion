use std::path::PathBuf;

use tauri::http::{header, Request, Response, StatusCode};

use crate::core::config::AppConfig;

const CACHE_CONTROL_VALUE: &str = "public, max-age=604800";

/// Builds the platform-appropriate local icon URL served by the `poe2icon` custom URI protocol.
///
/// On Windows (WebView2), Tauri v2 serves custom URI schemes registered with
/// `register_uri_scheme_protocol("poe2icon", ...)` over `http://poe2icon.localhost/...`.
#[cfg(windows)]
pub fn build_icon_url(kind: &str, filename: &str) -> String {
    format!("http://poe2icon.localhost/{kind}/{filename}")
}

/// Builds the platform-appropriate local icon URL served by the `poe2icon` custom URI protocol.
#[cfg(not(windows))]
pub fn build_icon_url(kind: &str, filename: &str) -> String {
    format!("poe2icon://localhost/{kind}/{filename}")
}

/// Handles incoming `poe2icon://` requests of the form `/{kind}/{filename}`.
///
/// Allowed `kind` values:
/// - `"gem"`  -> `AppConfig::cache_dir()/gem_icons_v3`
/// - `"item"` -> `AppConfig::cache_dir()/item_icons_v1`
pub fn handle_icon_request(request: Request<Vec<u8>>) -> Response<Vec<u8>> {
    let Some((kind, filename)) = parse_icon_path(request.uri().path()) else {
        return error_response(StatusCode::BAD_REQUEST, b"Invalid icon path");
    };

    let Some(mime) = mime_type_for_filename(filename) else {
        return error_response(StatusCode::BAD_REQUEST, b"Unsupported icon extension");
    };

    let Some(dir) = cache_dir_for_kind(kind) else {
        return error_response(StatusCode::BAD_REQUEST, b"Unknown icon kind");
    };

    let file_path = dir.join(filename);
    match std::fs::read(&file_path) {
        Ok(bytes) => Response::builder()
            .status(StatusCode::OK)
            .header(header::CONTENT_TYPE, mime)
            .header(header::CACHE_CONTROL, CACHE_CONTROL_VALUE)
            .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
            .body(bytes)
            .unwrap_or_else(|_| error_response(StatusCode::INTERNAL_SERVER_ERROR, b"Response error")),
        Err(_) => error_response(StatusCode::NOT_FOUND, b"Icon not found"),
    }
}

fn cache_dir_for_kind(kind: &str) -> Option<PathBuf> {
    match kind {
        "gem" => Some(AppConfig::cache_dir().join("gem_icons_v3")),
        "item" => Some(AppConfig::cache_dir().join("item_icons_v1")),
        _ => None,
    }
}

fn parse_icon_path(path: &str) -> Option<(&str, &str)> {
    let trimmed = path.strip_prefix('/')?;
    let (kind, filename) = trimmed.split_once('/')?;

    if !matches!(kind, "gem" | "item") {
        return None;
    }

    if !is_valid_filename(filename) {
        return None;
    }

    Some((kind, filename))
}

fn is_valid_filename(filename: &str) -> bool {
    if filename.is_empty()
        || filename.contains('/')
        || filename.contains('\\')
        || filename.contains("..")
    {
        return false;
    }

    let Some((stem, ext)) = filename.rsplit_once('.') else {
        return false;
    };

    if stem.is_empty()
        || !stem
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return false;
    }

    matches!(ext, "webp" | "png" | "jpg")
}

fn mime_type_for_filename(filename: &str) -> Option<&'static str> {
    let (_, ext) = filename.rsplit_once('.')?;
    match ext {
        "webp" => Some("image/webp"),
        "png" => Some("image/png"),
        "jpg" => Some("image/jpeg"),
        _ => None,
    }
}

fn error_response(status: StatusCode, body: &[u8]) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .body(body.to_vec())
        .unwrap_or_else(|_| Response::new(Vec::new()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_traversal_and_invalid_paths() {
        assert_eq!(parse_icon_path("/../settings.json"), None);
        assert_eq!(parse_icon_path("/gem/../../foo.png"), None);
        assert_eq!(parse_icon_path("/item/../gem/icon.webp"), None);
        assert_eq!(parse_icon_path("/gem/sub/icon.webp"), None);
        assert_eq!(parse_icon_path("/gem/icon\\evil.webp"), None);
        assert_eq!(parse_icon_path("/gem/icon..webp"), None);
        assert_eq!(parse_icon_path("/gem/.webp"), None);
        assert_eq!(parse_icon_path("/gem/foo.svg"), None);
        assert_eq!(parse_icon_path("/gem/foo.bar.png"), None);
        assert_eq!(parse_icon_path("/gem/foo-bar.png"), None);
        assert_eq!(parse_icon_path("/other/foo.png"), None);
        assert_eq!(parse_icon_path("gem/foo.png"), None);
    }

    #[test]
    fn parses_valid_icon_paths() {
        assert_eq!(
            parse_icon_path("/gem/brutality_ii.webp"),
            Some(("gem", "brutality_ii.webp"))
        );
        assert_eq!(
            parse_icon_path("/item/dualstring_bow.png"),
            Some(("item", "dualstring_bow.png"))
        );
        assert_eq!(
            parse_icon_path("/item/queen_of_the_forest_1.jpg"),
            Some(("item", "queen_of_the_forest_1.jpg"))
        );
    }

    #[test]
    fn maps_supported_mime_types() {
        assert_eq!(mime_type_for_filename("icon.webp"), Some("image/webp"));
        assert_eq!(mime_type_for_filename("icon.png"), Some("image/png"));
        assert_eq!(mime_type_for_filename("icon.jpg"), Some("image/jpeg"));
        assert_eq!(mime_type_for_filename("icon.jpeg"), None);
        assert_eq!(mime_type_for_filename("icon.svg"), None);
        assert_eq!(mime_type_for_filename("icon"), None);
    }

    #[test]
    fn builds_platform_icon_url() {
        let url = build_icon_url("gem", "brutality_ii.webp");
        #[cfg(windows)]
        assert_eq!(url, "http://poe2icon.localhost/gem/brutality_ii.webp");
        #[cfg(not(windows))]
        assert_eq!(url, "poe2icon://localhost/gem/brutality_ii.webp");
    }

    #[test]
    fn handler_returns_bad_request_for_traversal() {
        let req = Request::builder()
            .uri("http://poe2icon.localhost/gem/../../settings.json")
            .body(Vec::new())
            .unwrap();
        let resp = handle_icon_request(req);
        assert_eq!(resp.status(), StatusCode::BAD_REQUEST);
    }

    #[test]
    fn handler_returns_not_found_for_missing_valid_icon() {
        let req = Request::builder()
            .uri("http://poe2icon.localhost/gem/definitely_nonexistent_test_icon_99999.webp")
            .body(Vec::new())
            .unwrap();
        let resp = handle_icon_request(req);
        assert_eq!(resp.status(), StatusCode::NOT_FOUND);
    }
}
