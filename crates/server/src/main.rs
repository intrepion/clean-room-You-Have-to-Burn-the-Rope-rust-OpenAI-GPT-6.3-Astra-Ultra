use std::{env, error::Error};

use axum::http::Uri;
use bellwake_server::{app, load_server_id};
use tokio::net::TcpListener;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let db = env::var_os("BELLWAKE_DB").unwrap_or_else(|| "bellwake.sqlite".into());
    let bind = env::var("BELLWAKE_BIND").unwrap_or_else(|_| "127.0.0.1:8080".into());
    let origin = match env::var("BELLWAKE_ORIGIN") {
        Ok(value) => {
            let uri = value.parse::<Uri>()?;
            if !matches!(uri.scheme_str(), Some("http" | "https"))
                || uri.host().is_none_or(str::is_empty)
                || value.contains(['@', '#', ','])
                || uri.path() != "/"
                || uri.query().is_some()
            {
                return Err("BELLWAKE_ORIGIN must be a single HTTP(S) origin".into());
            }
            Some(value.trim_end_matches('/').parse()?)
        }
        Err(env::VarError::NotPresent) => None,
        Err(e) => return Err(e.into()),
    };
    let router = app(load_server_id(db)?, origin);
    let listener = TcpListener::bind(bind).await?;
    eprintln!("Bellwake listening on http://{}", listener.local_addr()?);
    axum::serve(listener, router).await?;
    Ok(())
}
