// blockchain.rs - Core blockchain logic: hashing, mining, validation

use sha2::{Sha256, Digest};
use chrono::Utc;
use crate::models::{Block, Transaction};

/// Difficulty level: number of leading zeros required in the hash
/// Higher = slower mining. Keep at 3-4 for demo purposes.
const MINING_DIFFICULTY: usize = 3;

/// Compute the SHA-256 hash of a block's contents
pub fn calculate_hash(
    index: u64,
    timestamp: i64,
    transactions: &[Transaction],
    previous_hash: &str,
    nonce: u64,
) -> String {
    // Serialize all block fields into a single string for hashing
    let transactions_str = serde_json::to_string(transactions)
        .unwrap_or_default();

    let input = format!(
        "{}{}{}{}{}",
        index, timestamp, transactions_str, previous_hash, nonce
    );

    // Compute SHA-256
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

/// Create the very first block in the chain (no previous hash)
pub fn create_genesis_block() -> Block {
    let timestamp = Utc::now().timestamp_millis();
    let transactions: Vec<Transaction> = vec![];
    let previous_hash = "0".repeat(64); // Genesis has no real parent

    // Mine the genesis block just like any other
    let (nonce, hash) = mine_block(0, timestamp, &transactions, &previous_hash);

    Block {
        index: 0,
        timestamp,
        transactions,
        previous_hash,
        hash,
        nonce,
    }
}

/// Proof-of-Work: increment nonce until we find a hash with required leading zeros
pub fn mine_block(
    index: u64,
    timestamp: i64,
    transactions: &[Transaction],
    previous_hash: &str,
) -> (u64, String) {
    let target = "0".repeat(MINING_DIFFICULTY); // e.g. "000"
    let mut nonce: u64 = 0;

    loop {
        let hash = calculate_hash(index, timestamp, transactions, previous_hash, nonce);

        // Check if hash satisfies the difficulty requirement
        if hash.starts_with(&target) {
            return (nonce, hash);
        }
        nonce += 1;
    }
}

/// Validate the entire blockchain:
/// 1. Each block's hash must be correctly computed
/// 2. Each block's previous_hash must match the prior block's hash
pub fn validate_chain(chain: &[Block]) -> bool {
    for i in 1..chain.len() {
        let current = &chain[i];
        let previous = &chain[i - 1];

        // Recompute the expected hash
        let expected_hash = calculate_hash(
            current.index,
            current.timestamp,
            &current.transactions,
            &current.previous_hash,
            current.nonce,
        );

        // Verify the stored hash is correct
        if current.hash != expected_hash {
            return false;
        }

        // Verify the chain link
        if current.previous_hash != previous.hash {
            return false;
        }
    }
    true
}
