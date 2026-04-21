# ⛓️ ChainLedger — Private Blockchain Network

A working educational prototype of a private blockchain with proof-of-work mining,
wallet management, and transaction history. Built with **Rust (Actix-web)** backend
and **React** frontend.

---

## 📁 Project Structure

```
blockchain-project/
├── backend/                  ← Rust Actix-web server
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs           ← Entry point, server setup, shared state
│       ├── blockchain.rs     ← Hashing, mining (PoW), chain validation
│       ├── models.rs         ← Block, Transaction, request/response types
│       └── routes.rs         ← All REST API handlers
│
└── frontend/                 ← React app
    ├── package.json
    ├── .env                  ← API base URL config
    └── src/
        ├── App.jsx           ← Root component + page routing
        ├── styles.css        ← All styles (dark terminal theme)
        ├── index.js          ← React entry point
        ├── services/
        │   └── api.js        ← Axios wrappers for all API calls
        ├── components/
        │   ├── Navbar.jsx    ← Navigation bar
        │   ├── BlockCard.jsx ← Single block display with expandable TXs
        │   ├── TransactionRow.jsx ← Single TX row with status badge
        │   └── Alert.jsx     ← Success/error notifications
        └── pages/
            ├── Dashboard.jsx       ← Blockchain overview + all blocks
            ├── WalletPage.jsx      ← Create & list wallets
            ├── SendTransaction.jsx ← Submit transactions
            ├── TransactionHistory.jsx ← All TXs with filters
            └── MinePage.jsx        ← Trigger PoW mining
```

---

## ⚙️ Prerequisites

| Tool | Version | Install |
|------|---------|---------|
| Rust | ≥ 1.70  | https://rustup.rs |
| Node.js | ≥ 18  | https://nodejs.org |
| npm  | ≥ 9     | Comes with Node.js |

---

## 🚀 Running the Backend (Rust)

```bash
# 1. Navigate to backend directory
cd blockchain-project/backend

# 2. Build and run (first build downloads dependencies ~1-2 min)
cargo run

# You should see:
# ⛓️  Starting Blockchain Backend on http://localhost:8080
# 📦 Creating genesis block...
# ✅ Genesis block created: 000abc1234...
```

The server runs on **http://localhost:8080** with CORS enabled for localhost.

### Available API Endpoints

| Method | Endpoint         | Description                          |
|--------|-----------------|--------------------------------------|
| POST   | /wallet/create  | Create a new wallet (returns ID)     |
| GET    | /wallets        | List all wallets                     |
| POST   | /transaction    | Add a pending transaction            |
| GET    | /transactions   | All transactions (confirmed+pending) |
| GET    | /blocks         | Full blockchain + validity           |
| POST   | /mine           | Mine pending transactions into block |
| GET    | /chain/validate | Check chain integrity                |

### Test the API with curl

```bash
# Create a wallet
curl -X POST http://localhost:8080/wallet/create

# Send a transaction
curl -X POST http://localhost:8080/transaction \
  -H "Content-Type: application/json" \
  -d '{"sender":"wallet_abc","receiver":"wallet_xyz","amount":5.0}'

# Mine a block
curl -X POST http://localhost:8080/mine

# View the chain
curl http://localhost:8080/blocks
```

---

## 🌐 Running the Frontend (React)

```bash
# 1. Navigate to frontend directory
cd blockchain-project/frontend

# 2. Install dependencies
npm install

# 3. Start the dev server
npm start

# Opens at http://localhost:3000
```

> Make sure the Rust backend is running first — the UI connects to port 8080.

---

## 🎮 Usage Walkthrough

1. **Create Wallets** → Go to *Wallet* page → Click "Create Wallet" (make at least 2)
2. **Send Transaction** → Go to *Send* page → Pick sender/receiver, enter amount
3. **Mine a Block** → Go to *Mine* page → Click "Mine New Block" (takes a few seconds)
4. **View Chain** → Go to *Dashboard* → See your new block with transactions
5. **Transaction History** → Go to *History* → Filter by confirmed/pending

---

## 🔐 How It Works

### Block Structure
```
Block {
  index        // Position in chain (0 = genesis)
  timestamp    // Unix millisecond timestamp
  transactions // List of { sender, receiver, amount }
  previous_hash // Links this block to the prior one
  hash         // SHA-256 of all above + nonce
  nonce        // Number found via proof-of-work
}
```

### Proof-of-Work
The miner increments `nonce` from 0 until:
```
SHA256(index + timestamp + transactions + prev_hash + nonce)
  starts with "000"
```
Difficulty = 3 leading zeros. Adjust `MINING_DIFFICULTY` in `blockchain.rs` to change speed.

### Chain Validation
- Recomputes every block's hash from scratch
- Verifies `previous_hash` matches prior block's `hash`
- Any tampering breaks the chain

---

## ⚡ Configuration

### Change Mining Difficulty
In `backend/src/blockchain.rs`:
```rust
const MINING_DIFFICULTY: usize = 3; // increase = harder/slower
```

### Change Backend URL
In `frontend/.env`:
```
REACT_APP_API_URL=http://localhost:8080
```

---

## 🧪 Troubleshooting

| Problem | Fix |
|---------|-----|
| `cargo: command not found` | Install Rust from https://rustup.rs |
| `CORS error` in browser | Ensure backend is running on :8080 |
| Mining takes too long | Reduce `MINING_DIFFICULTY` to 2 |
| Wallets dropdown empty | Create wallets first on the Wallet page |
| Port 8080 in use | Change `.bind("127.0.0.1:8080")` in main.rs |

---

## 📚 Learning Goals

- Understand how blocks link via hashes
- See proof-of-work in action (nonce grinding)
- Observe confirmed vs pending transaction states  
- Grasp why blockchain tampering is detectable
