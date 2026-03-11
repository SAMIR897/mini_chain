use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

// ── Transaction ──────────────────────────────────────
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Transaction {
    sender: String,
    receiver: String,
    amount: f64,
}

// ── Block ────────────────────────────────────────────
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Block {
    index: u64,
    timestamp: String,
    transactions: Vec<Transaction>,
    previous_hash: String,
    hash: String,
    nonce: u64,
}

impl Block {
    fn new(index: u64, transactions: Vec<Transaction>, previous_hash: &str) -> Self {
        let mut block = Block {
            index,
            timestamp: Utc::now().to_rfc3339(),
            transactions,
            previous_hash: previous_hash.to_string(),
            hash: String::new(),
            nonce: 0,
        };
        block.hash = block.calculate_hash();
        block
    }

    fn calculate_hash(&self) -> String {
        let data = format!(
            "{}{}{}{}{}",
            self.index,
            self.timestamp,
            serde_json::to_string(&self.transactions).unwrap(),
            self.previous_hash,
            self.nonce,
        );
        let mut hasher = Sha256::new();
        hasher.update(data.as_bytes());
        format!("{:x}", hasher.finalize())
    }

    fn mine(&mut self, difficulty: usize) {
        let target = "0".repeat(difficulty);
        while &self.hash[..difficulty] != target {
            self.nonce += 1;
            self.hash = self.calculate_hash();
        }
        println!("⛏️  Block {} mined! Nonce: {} Hash: {}", self.index, self.nonce, self.hash);
    }
}

// ── Blockchain ───────────────────────────────────────
struct Blockchain {
    chain: Vec<Block>,
    difficulty: usize,
    pending_transactions: Vec<Transaction>,
}

impl Blockchain {
    fn new(difficulty: usize) -> Self {
        let genesis = Block::new(0, vec![], "0");
        println!("Genesis block created: {}", genesis.hash);
        Blockchain {
            chain: vec![genesis],
            difficulty,
            pending_transactions: Vec::new(),
        }
    }

    fn add_transaction(&mut self, tx: Transaction) {
        println!(
            "📝 New transaction: {} -> {} ({} coins)",
            tx.sender, tx.receiver, tx.amount
        );
        self.pending_transactions.push(tx);
    }

    fn mine_pending_transactions(&mut self) {
        if self.pending_transactions.is_empty() {
            println!("No pending transactions to mine.");
            return;
        }

        let previous_hash = self.chain.last().unwrap().hash.clone();
        let index = self.chain.len() as u64;

        let txs = std::mem::take(&mut self.pending_transactions);
        let mut block = Block::new(index, txs, &previous_hash);
        block.mine(self.difficulty);
        self.chain.push(block);
    }

    fn is_chain_valid(&self) -> bool {
        for i in 1..self.chain.len() {
            let current = &self.chain[i];
            let previous = &self.chain[i - 1];

            if current.hash != current.calculate_hash() {
                println!("❌ Block {} has been tampered with!", current.index);
                return false;
            }

            if current.previous_hash != previous.hash {
                println!(
                    "❌ Block {} has invalid previous hash link!",
                    current.index
                );
                return false;
            }
        }
        true
    }

    fn print_chain(&self) {
        println!("\n═══════════════════════════════════════");
        println!("           FULL BLOCKCHAIN             ");
        println!("═══════════════════════════════════════");
        for block in &self.chain {
            println!("Block #{}", block.index);
            println!("  Timestamp:     {}", block.timestamp);
            println!("  Transactions:  {}", block.transactions.len());
            for tx in &block.transactions {
                println!("    {} -> {} : {} coins", tx.sender, tx.receiver, tx.amount);
            }
            println!("  Previous Hash: {}", block.previous_hash);
            println!("  Hash:          {}", block.hash);
            println!("  Nonce:         {}", block.nonce);
            println!("───────────────────────────────────────");
        }
    }
}

fn main() {
    println!("🔗 Mini Blockchain - Proof of Work Demo\n");

    // Difficulty of 2 means hash must start with "00"
    let mut blockchain = Blockchain::new(2);

    // Add some transactions
    blockchain.add_transaction(Transaction {
        sender: "Alice".into(),
        receiver: "Bob".into(),
        amount: 50.0,
    });
    blockchain.add_transaction(Transaction {
        sender: "Bob".into(),
        receiver: "Charlie".into(),
        amount: 25.0,
    });

    println!("\nMining block 1...");
    blockchain.mine_pending_transactions();

    // Add more transactions
    blockchain.add_transaction(Transaction {
        sender: "Charlie".into(),
        receiver: "Alice".into(),
        amount: 10.0,
    });
    blockchain.add_transaction(Transaction {
        sender: "Alice".into(),
        receiver: "Dave".into(),
        amount: 5.0,
    });

    println!("\nMining block 2...");
    blockchain.mine_pending_transactions();

    // Add one more block
    blockchain.add_transaction(Transaction {
        sender: "Dave".into(),
        receiver: "Eve".into(),
        amount: 3.0,
    });

    println!("\nMining block 3...");
    blockchain.mine_pending_transactions();

    // Print the full chain
    blockchain.print_chain();

    // Validate
    let valid = blockchain.is_chain_valid();
    if valid {
        println!("✅ Blockchain is valid!");
    } else {
        println!("❌ Blockchain is NOT valid!");
    }

    // Serialize to JSON
    let json = serde_json::to_string_pretty(&blockchain.chain).unwrap();
    std::fs::write("blockchain.json", &json).unwrap_or_else(|e| {
        println!("Warning: Could not save blockchain.json: {}", e);
    });
    println!("\n💾 Blockchain saved to blockchain.json");
}
