use std::{path::Path, sync::Arc};

use axum::http::{HeaderName, HeaderValue, Method, header::CONTENT_TYPE};
use connectrpc::{ConnectRpcService, RequestContext, Response, ServiceRequest, ServiceResult};
use rusqlite::Connection;
use tower_http::cors::CorsLayer;

/// Read the public identifier for this installation once, before accepting requests.
pub fn load_server_id(path: impl AsRef<Path>) -> rusqlite::Result<String> {
    let db = Connection::open(path)?;
    db.execute_batch(
        "CREATE TABLE IF NOT EXISTS installation (
            singleton INTEGER PRIMARY KEY CHECK (singleton = 1),
            server_id TEXT NOT NULL
         );
         INSERT INTO installation VALUES (1, lower(hex(randomblob(16))))
            ON CONFLICT(singleton) DO NOTHING;",
    )?;
    db.query_row(
        "SELECT server_id FROM installation WHERE singleton = 1",
        [],
        |row| row.get(0),
    )
}

pub mod proto {
    connectrpc::include_generated!();
}
use proto::bellwake::v1::{GameService, GetCapabilitiesRequest, GetCapabilitiesResponse};

struct Game {
    server_id: String,
}

#[allow(refining_impl_trait)]
impl GameService for Game {
    async fn get_capabilities(
        &self,
        _context: RequestContext,
        _request: ServiceRequest<'_, GetCapabilitiesRequest>,
    ) -> ServiceResult<GetCapabilitiesResponse> {
        Response::ok(GetCapabilitiesResponse {
            api_version: 1,
            server_id: self.server_id.clone(),
            ..Default::default()
        })
    }
}

/// The same handler without Axum routing, useful for comparing Tower stacks.
pub fn rpc_service(server_id: String) -> ConnectRpcService {
    connectrpc::Router::new()
        .add_service(Arc::new(Game { server_id }))
        .into_axum_service()
}

/// Mount discovery and optionally allow requests from one browser origin.
pub fn app(server_id: String, allowed_origin: Option<HeaderValue>) -> axum::Router {
    let router = axum::Router::new().fallback_service(rpc_service(server_id));
    match allowed_origin {
        Some(origin) => router.layer(
            CorsLayer::new()
                .allow_origin([origin])
                .allow_methods([Method::POST])
                .allow_headers([
                    CONTENT_TYPE,
                    HeaderName::from_static("connect-protocol-version"),
                ]),
        ),
        None => router,
    }
}
