use axum::{
    extract::Json,
    http::StatusCode,
    routing::{get, post},
    Router,
};
use repomd_core::{generate_with_stats, is_remote, Config, GenerationStats, Preset, DEFAULT_TOKENS};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use tower_http::cors::CorsLayer;

#[derive(Deserialize)]
struct GenerateRequest {
    source: String,
    preset: Option<String>,
    max_tokens: Option<usize>,
    #[serde(default)]
    options: GenerateOptions,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct GenerateOptions {
    include_tests: bool,
    focus: Option<String>,
}

#[derive(Serialize)]
struct GenerateResponse {
    id: String,
    output: String,
    stats: ResponseStats,
}

#[derive(Serialize)]
struct ResponseStats {
    output_tokens: usize,
    #[serde(flatten)]
    details: GenerationStats,
}

type ApiError = (StatusCode, Json<serde_json::Value>);

fn error(status: StatusCode, message: impl ToString) -> ApiError {
    (status, Json(serde_json::json!({ "error": message.to_string() })))
}

/// Anyone who can reach the port could otherwise read any folder on this machine.
fn local_paths_allowed() -> bool {
    std::env::var("REPOMD_API_ALLOW_LOCAL").is_ok_and(|v| v == "1")
}

fn to_config(request: GenerateRequest, allow_local: bool) -> Result<Config, ApiError> {
    if !allow_local && !is_remote(&request.source) {
        return Err(error(
            StatusCode::FORBIDDEN,
            "source must be a repository URL; set REPOMD_API_ALLOW_LOCAL=1 on the server to allow local folders",
        ));
    }
    let preset = match request.preset.as_deref() {
        None | Some("auto") => None,
        Some(name) => Some(
            Preset::from_name(name)
                .ok_or_else(|| error(StatusCode::BAD_REQUEST, format!("unknown preset \"{name}\"")))?
                .level(),
        ),
    };
    Ok(Config {
        source: Some(request.source),
        target_tokens: Some(request.max_tokens.unwrap_or(DEFAULT_TOKENS)),
        preset,
        output_path: None,
        include_tests: request.options.include_tests,
        focus: request.options.focus,
    })
}

async fn generate_context(Json(request): Json<GenerateRequest>) -> Result<Json<GenerateResponse>, ApiError> {
    let config = to_config(request, local_paths_allowed())?;
    // Cloning and parsing block, so they must not run on the async workers.
    let result = tokio::task::spawn_blocking(move || generate_with_stats(config))
        .await
        .map_err(|e| error(StatusCode::INTERNAL_SERVER_ERROR, e))?
        .map_err(|e| error(StatusCode::UNPROCESSABLE_ENTITY, e))?;
    Ok(Json(GenerateResponse {
        id: format!("rmd_{}", uuid::Uuid::new_v4().simple()),
        output: result.markdown,
        stats: ResponseStats { output_tokens: result.stats.total_tokens, details: result.stats },
    }))
}

async fn health_check() -> &'static str {
    "repomd API is operational"
}

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let app = Router::new()
        .route("/generate", post(generate_context))
        .route("/health", get(health_check))
        .layer(CorsLayer::permissive());

    let addr = SocketAddr::from(([0, 0, 0, 0], 8080));
    tracing::info!("repomd API listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(source: &str, preset: Option<&str>) -> GenerateRequest {
        GenerateRequest {
            source: source.into(),
            preset: preset.map(String::from),
            max_tokens: None,
            options: Default::default(),
        }
    }

    #[test]
    fn local_folders_are_refused_unless_enabled() {
        assert_eq!(to_config(request("/etc", None), false).unwrap_err().0, StatusCode::FORBIDDEN);
        assert!(to_config(request("/srv/code", None), true).is_ok());
        assert!(to_config(request("https://github.com/a/b", None), false).is_ok());
    }

    #[test]
    fn unknown_presets_are_refused() {
        let url = "https://github.com/a/b";
        assert_eq!(to_config(request(url, Some("ulta")), false).unwrap_err().0, StatusCode::BAD_REQUEST);
        assert_eq!(to_config(request(url, Some("ultra")), false).unwrap().preset, Some(4));
    }
}
