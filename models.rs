// models.rs - Core data structures for the blockchain

use serde::{Deserialize, Serialize};
use chrono::Utc;

/// Represents a single financial transaction between two wallets
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub sender: String,
    pub receiver: String,
    pub amount: f64,
    pub timestamp: i64,
}

impl Transaction {
    /// Create a new transaction with the current timestamp
    pub fn new(sender: String, receiver: String, amount: f64) -> Self {
        Transaction {
            sender,
            receiver,
            amount,
            timestamp: Utc::now().timestamp_millis(),
        }
    }
}

/// Represents a single block in the blockchain
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub index: u64,
    pub timestamp: i64,
    pub transactions: Vec<Transaction>,
    pub previous_hash: String,
    pub hash: String,
    pub nonce: u64,
}

/// Request body for creating a transaction via the API
#[derive(Debug, Deserialize)]
pub struct TransactionRequest {
    pub sender: String,
    pub receiver: String,
    pub amount: f64,
}

/// Response returned when a new wallet is created
#[derive(Debug, Serialize)]
pub struct WalletResponse {
    pub wallet_id: String,
    pub message: String,
}

/// Response returned after mining a block
#[derive(Debug, Serialize)]
pub struct MineResponse {
    pub message: String,
    pub block: Block,
}

/// Generic API response wrapper
#[derive(Debug, Serialize)]
pub struct ApiResponse<T: Serialize> {
    pub success: bool,
    pub data: T,
}
