use std::{convert::Infallible, fmt::Debug};

use axum::{
    body::{Body, Bytes, HttpBody},
    http::{Request, Response},
};
use bellwake_server::{app, proto::bellwake::v1::GetCapabilitiesResponse, rpc_service};
use buffa::Message;
use criterion::{Criterion, criterion_group, criterion_main};
use http_body_util::BodyExt;
use tokio::runtime::Builder;
use tower::{Service, ServiceExt};

const SERVER_ID: &str = "f9b8dc1c271299ea40e4b6f328245a66";

fn bench_route<B, S>(c: &mut Criterion, name: &str, service: S)
where
    S: Service<Request<Body>, Response = Response<B>, Error = Infallible> + Clone,
    B: HttpBody<Data = Bytes>,
    B::Error: Debug,
{
    let runtime = Builder::new_current_thread().enable_all().build().unwrap();
    for (codec, payload) in [("json", "{}"), ("proto", "")] {
        let mime = format!("application/{codec}");
        let call = || async {
            let request = Request::post("/bellwake.v1.GameService/GetCapabilities")
                .header("content-type", &mime)
                .header("connect-protocol-version", "1")
                .body(Body::from(payload))
                .unwrap();
            let response = service.clone().oneshot(request).await.unwrap();
            let status = response.status();
            let bytes = response.into_body().collect().await.unwrap().to_bytes();
            (status, bytes)
        };
        // Validate the response before measuring, so a fast error cannot win.
        let (status, bytes) = runtime.block_on(call());
        assert!(status.is_success());
        let response: GetCapabilitiesResponse = if codec == "json" {
            serde_json::from_slice(&bytes).unwrap()
        } else {
            GetCapabilitiesResponse::decode_from_slice(&bytes).unwrap()
        };
        assert_eq!(response.api_version, 1);
        assert_eq!(response.server_id, SERVER_ID);
        assert!(response.enabled_features.is_empty());
        c.bench_function(&format!("discovery/{name}/{codec}"), |b| {
            b.to_async(&runtime).iter(call)
        });
    }
}

fn discovery(c: &mut Criterion) {
    bench_route(c, "axum-connect", app(SERVER_ID.into(), None));
    bench_route(c, "tower-connect", rpc_service(SERVER_ID.into()));
}

fn identity(c: &mut Criterion) {
    use redb::{Database, ReadableDatabase, TableDefinition};

    // One indexed key mapped to the same owned string in each on-disk database.
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("service.sqlite");
    let id = bellwake_server::load_server_id(&path).unwrap();
    let db = rusqlite::Connection::open(path).unwrap();
    let mut statement = db
        .prepare("SELECT server_id FROM installation WHERE singleton = 1")
        .unwrap();
    let mut sql_read = || {
        statement
            .query_row([], |row| row.get::<_, String>(0))
            .unwrap()
    };

    const TABLE: TableDefinition<u64, &str> = TableDefinition::new("installation");
    let other = Database::create(dir.path().join("service.redb")).unwrap();
    let write = other.begin_write().unwrap();
    write
        .open_table(TABLE)
        .unwrap()
        .insert(1, id.as_str())
        .unwrap();
    write.commit().unwrap();
    let key_read = || {
        let txn = other.begin_read().unwrap();
        let table = txn.open_table(TABLE).unwrap();
        table.get_owned(1).unwrap().unwrap().value().to_owned()
    };

    assert_eq!(sql_read(), id);
    assert_eq!(key_read(), id);
    c.bench_function("identity/rusqlite", |b| b.iter(&mut sql_read));
    c.bench_function("identity/redb", |b| b.iter(key_read));
}

criterion_group!(alternatives, discovery, identity);
criterion_main!(alternatives);
