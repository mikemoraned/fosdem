use axum::{
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use axum_extra::{TypedHeader, headers};

use super::base_url::base_url_from_host;

#[tracing::instrument]
pub async fn robots(TypedHeader(host): TypedHeader<headers::Host>) -> Response {
    let base_url = if let Ok(url) = base_url_from_host(&host.to_string()) {
        url
    } else {
        return (StatusCode::BAD_REQUEST, "Invalid host").into_response();
    };

    (
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        format!(
            "User-agent: *\nAllow: /\nDisallow: /*/random/\n\nSitemap: {}/sitemap.xml\n",
            base_url
        ),
    )
        .into_response()
}
