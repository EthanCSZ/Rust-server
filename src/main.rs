mod db;
mod prelude;
pub mod route;
pub mod types;
pub mod utils;

use prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = load_config()?;
    let tls_config =
        RustlsConfig::from_pem_file(&config.cert_config.cert_path, &config.cert_config.key_path)
            .await?;

    let pool = PgPoolOptions::new()
        .max_connections(config.db_config.max_connections)
        .connect(&config.db_config.url)
        .await?;

    println!("Database connected");
    let app = new_app(pool);

    let server_socket: SocketAddr =
        SocketAddr::new(config.server_config.ip, config.server_config.port);

    axum_server::bind_rustls(server_socket, tls_config)
        .serve(app.into_make_service())
        .await?;

    Ok(())
}
