mod db;
mod prelude;
pub mod route;
pub mod types;
pub mod utils;

use prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = load_config()?;

    let pool = PgPoolOptions::new()
        .max_connections(config.db_config.max_connections)
        .connect(&config.db_config.url)
        .await?;

    println!("Database connected");
    let app = new_app(pool);

    let server_socket: SocketAddrV4 =
        SocketAddrV4::new(config.server_config.ip, config.server_config.port);
    let listener = TcpListener::bind(server_socket).await?;

    axum::serve(listener, app).await?;

    Ok(())
}
