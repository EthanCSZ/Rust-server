mod db;
mod prelude;
pub mod route;
pub mod types;
pub mod utils;

use prelude::*;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let db_url = std::env::var("DATABASE_URL").expect("No DATABASE_URL found.");
    let pool = PgPoolOptions::new()
        .max_connections(5)
        .connect(&db_url)
        .await?;

    println!("Database connected");
    let app = new_app(pool);

    let server_socket: SocketAddrV4 = "127.0.0.1:8080".parse().unwrap();
    let listener = TcpListener::bind(server_socket).await?;

    axum::serve(listener, app).await?;

    Ok(())
}
