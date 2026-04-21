// main.rs - Entry point for the blockchain backend server
// Run with: cargo run
// Server starts on http://localhost:8080

mod blockchain;
mod models;
mod routes;

use actix_cors::Cors;
use actix_web::{web, App, HttpServer};
use std::sync::Mutex;

use blockchain::create_genesis_block;
use models::{Block, Transaction};

/// Shared application state - stored in memory (no database needed)
pub struct AppState {
    /// The full blockchain (list of mined blocks)
    pub blockchain: Mutex<Vec<Block>>,
    /// Transactions waiting to be included in the next block
    pub pending_transactions: Mutex<Vec<Transaction>>,
    /// All registered wallet IDs
    pub wallets: Mutex<Vec<String>>,
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("⛓️  Starting Blockchain Backend on http://localhost:8080");
    println!("📦 Creating genesis block...");

    // Initialize the chain with the genesis block
    let genesis = create_genesis_block();
    println!("✅ Genesis block created: {}", &genesis.hash[..16]);

    // Create shared application state wrapped in Arc<Mutex<>>
    let app_state = web::Data::new(AppState {
        blockchain: Mutex::new(vec![genesis]),
        pending_transactions: Mutex::new(vec![]),
        wallets: Mutex::new(vec![]),
    });

    // Start the HTTP server
    HttpServer::new(move || {
        // Configure CORS to allow requests from the React frontend
        let cors = Cors::default()
            .allow_any_origin()
            .allow_any_method()
            .allow_any_header()
            .max_age(3600);

        App::new()
            .wrap(cors)
            .app_data(app_state.clone())
            // Wallet routes
            .route("/wallet/create", web::post().to(routes::create_wallet))
            .route("/wallets", web::get().to(routes::get_wallets))
            // Transaction routes
            .route("/transaction", web::post().to(routes::add_transaction))
            .route("/transactions", web::get().to(routes::get_transactions))
            // Block routes
            .route("/blocks", web::get().to(routes::get_blocks))
            .route("/mine", web::post().to(routes::mine_new_block))
            .route("/chain/validate", web::get().to(routes::validate_blockchain))
    })
    .bind("127.0.0.1:8080")?
    .run()
    .await
}
