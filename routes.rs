// routes.rs - REST API route handlers for the blockchain

use actix_web::{web, HttpResponse, Responder};
use chrono::Utc;
use uuid::Uuid;

use crate::blockchain::{mine_block, validate_chain};
use crate::models::{
    ApiResponse, Block, MineResponse, Transaction, TransactionRequest, WalletResponse,
};
use crate::AppState;

/// POST /wallet/create
/// Generates a new unique wallet ID (UUID-based)
pub async fn create_wallet(data: web::Data<AppState>) -> impl Responder {
    let wallet_id = format!("wallet_{}", Uuid::new_v4().to_string().replace("-", "")[..16].to_string());

    // Store the wallet in shared state
    let mut wallets = data.wallets.lock().unwrap();
    wallets.push(wallet_id.clone());

    HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: WalletResponse {
            wallet_id,
            message: "Wallet created successfully".to_string(),
        },
    })
}

/// GET /wallets
/// Returns a list of all created wallet IDs
pub async fn get_wallets(data: web::Data<AppState>) -> impl Responder {
    let wallets = data.wallets.lock().unwrap();
    HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: wallets.clone(),
    })
}

/// POST /transaction
/// Adds a new pending transaction to the pool
pub async fn add_transaction(
    data: web::Data<AppState>,
    body: web::Json<TransactionRequest>,
) -> impl Responder {
    // Basic validation
    if body.amount <= 0.0 {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "success": false,
            "error": "Amount must be greater than 0"
        }));
    }

    if body.sender == body.receiver {
        return HttpResponse::BadRequest().json(serde_json::json!({
            "success": false,
            "error": "Sender and receiver cannot be the same"
        }));
    }

    let tx = Transaction::new(
        body.sender.clone(),
        body.receiver.clone(),
        body.amount,
    );

    let mut pending = data.pending_transactions.lock().unwrap();
    pending.push(tx.clone());

    HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: serde_json::json!({
            "message": "Transaction added to pending pool",
            "transaction": tx,
            "pending_count": pending.len()
        }),
    })
}

/// GET /transactions
/// Returns all transactions across all mined blocks + pending pool
pub async fn get_transactions(data: web::Data<AppState>) -> impl Responder {
    let chain = data.blockchain.lock().unwrap();
    let pending = data.pending_transactions.lock().unwrap();

    // Collect all transactions from mined blocks
    let mut all_transactions: Vec<serde_json::Value> = vec![];

    for block in chain.iter() {
        for tx in &block.transactions {
            all_transactions.push(serde_json::json!({
                "sender": tx.sender,
                "receiver": tx.receiver,
                "amount": tx.amount,
                "timestamp": tx.timestamp,
                "block_index": block.index,
                "status": "confirmed"
            }));
        }
    }

    // Add pending (unmined) transactions
    for tx in pending.iter() {
        all_transactions.push(serde_json::json!({
            "sender": tx.sender,
            "receiver": tx.receiver,
            "amount": tx.amount,
            "timestamp": tx.timestamp,
            "block_index": null,
            "status": "pending"
        }));
    }

    // Sort by timestamp descending (most recent first)
    all_transactions.sort_by(|a, b| {
        let a_ts = a["timestamp"].as_i64().unwrap_or(0);
        let b_ts = b["timestamp"].as_i64().unwrap_or(0);
        b_ts.cmp(&a_ts)
    });

    HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: all_transactions,
    })
}

/// GET /blocks
/// Returns the full blockchain
pub async fn get_blocks(data: web::Data<AppState>) -> impl Responder {
    let chain = data.blockchain.lock().unwrap();
    let is_valid = validate_chain(&chain);

    HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": {
            "chain": *chain,
            "length": chain.len(),
            "is_valid": is_valid
        }
    }))
}

/// POST /mine
/// Mines a new block with all pending transactions
pub async fn mine_new_block(data: web::Data<AppState>) -> impl Responder {
    let mut chain = data.blockchain.lock().unwrap();
    let mut pending = data.pending_transactions.lock().unwrap();

    // Get the hash of the last block to link the new block
    let previous_hash = chain.last()
        .map(|b| b.hash.clone())
        .unwrap_or_else(|| "0".repeat(64));

    let index = chain.len() as u64;
    let timestamp = Utc::now().timestamp_millis();
    let transactions = pending.clone();

    // Perform proof-of-work mining
    let (nonce, hash) = mine_block(index, timestamp, &transactions, &previous_hash);

    let new_block = Block {
        index,
        timestamp,
        transactions,
        previous_hash,
        hash,
        nonce,
    };

    // Add block to chain and clear pending transactions
    chain.push(new_block.clone());
    pending.clear();

    HttpResponse::Ok().json(ApiResponse {
        success: true,
        data: MineResponse {
            message: format!("Block #{} mined successfully! Nonce: {}", index, nonce),
            block: new_block,
        },
    })
}

/// GET /chain/validate
/// Checks whether the blockchain is valid/untampered
pub async fn validate_blockchain(data: web::Data<AppState>) -> impl Responder {
    let chain = data.blockchain.lock().unwrap();
    let is_valid = validate_chain(&chain);

    HttpResponse::Ok().json(serde_json::json!({
        "success": true,
        "data": {
            "is_valid": is_valid,
            "chain_length": chain.len(),
            "message": if is_valid { "Blockchain is valid ✓" } else { "Blockchain is INVALID ✗" }
        }
    }))
}
