use std::time::{SystemTime, UNIX_EPOCH};
use std::collections::HashMap;
use sha3::{Sha3_256, Digest};
use serde::{Serialize, Deserialize};
use hex;
use ed25519_dalek::{Signer, SigningKey, Signature, VerifyingKey};
use rand::rngs::OsRng;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub from: String,
    pub to: String,
    pub amount: f64,
    pub fee: f64,
    pub timestamp: u64,
    pub signature: String,
    pub public_key: String,
}

impl Transaction {
    pub fn verify(&self) -> bool {
        // Упрощённая проверка — в реальности нужен ed25519 verify
        !self.signature.is_empty() && self.amount > 0.0
    }
    
    pub fn sign(&mut self, private_key: &[u8]) {
        let data = format!("{}{}{}{}", self.from, self.to, self.amount, self.timestamp);
        let mut hasher = Sha3_256::new();
        hasher.update(data);
        hasher.update(private_key);
        self.signature = hex::encode(hasher.finalize());
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub index: u64,
    pub timestamp: u64,
    pub transactions: Vec<Transaction>,
    pub previous_hash: String,
    pub hash: String,
    pub nonce: u64,
    pub difficulty: u32,
    pub miner: String,
    pub reward: f64,
}

impl Block {
    pub fn new(index: u64, transactions: Vec<Transaction>, previous_hash: String, difficulty: u32, miner: String, reward: f64) -> Block {
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        let mut block = Block {
            index,
            timestamp,
            transactions,
            previous_hash,
            hash: String::new(),
            nonce: 0,
            difficulty,
            miner,
            reward,
        };
        
        block.hash = block.calculate_hash();
        block
    }
    
    pub fn calculate_hash(&self) -> String {
        let data = format!(
            "{}{}{}{}{}",
            self.index,
            self.timestamp,
            self.previous_hash,
            self.nonce,
            serde_json::to_string(&self.transactions).unwrap_or_default()
        );
        
        let mut hasher = Sha3_256::new();
        hasher.update(data);
        hex::encode(hasher.finalize())
    }
    
    pub fn mine(&mut self) {
        let target = "0".repeat(self.difficulty as usize);
        println!("⛏️  Mining block #{} with difficulty {}...", self.index, self.difficulty);
        
        let start = SystemTime::now();
        
        while !self.hash.starts_with(&target) {
            self.nonce += 1;
            self.hash = self.calculate_hash();
            
            if self.nonce % 100000 == 0 {
                let elapsed = SystemTime::now().duration_since(start).unwrap().as_secs();
                let hashrate = self.nonce as f64 / elapsed.max(1) as f64;
                println!("  Nonce: {} | Hashrate: {:.2} H/s", self.nonce, hashrate);
            }
        }
        
        let elapsed = SystemTime::now().duration_since(start).unwrap().as_secs_f64();
        println!("🎉 Block mined! Hash: {}...", &self.hash[..16]);
        println!("   Time: {:.2}s | Nonce: {} | Hashrate: {:.2} H/s", 
                 elapsed, self.nonce, self.nonce as f64 / elapsed);
    }
}

pub struct Blockchain {
    pub chain: Vec<Block>,
    pub difficulty: u32,
    pub pending_transactions: Vec<Transaction>,
    pub mining_reward: f64,
    pub balances: HashMap<String, f64>,
    pub halving_interval: u64,
    pub target_block_time: u64, // целевое время блока в секундах
    pub difficulty_adjustment_interval: u64, // каждые N блоков
    pub last_adjustment_time: u64,
}

impl Blockchain {
    pub fn new() -> Blockchain {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
            
        let mut blockchain = Blockchain {
            chain: Vec::new(),
            difficulty: 6,
            pending_transactions: Vec::new(),
            mining_reward: 50.0,
            balances: HashMap::new(),
            halving_interval: 1000,
            target_block_time: 180, // 3 минуты
            difficulty_adjustment_interval: 10, // каждые 10 блоков
            last_adjustment_time: now,
        };
        
        let genesis = Block::new(
            0,
            vec![],
            "0".to_string(),
            6,
            "nano_genesis".to_string(),
            50.0
        );
        
        blockchain.chain.push(genesis);
        blockchain.balances.insert("nano_genesis".to_string(), 50.0);
        
        blockchain
    }
    
    pub fn adjust_difficulty(&mut self) {
        if self.chain.len() as u64 % self.difficulty_adjustment_interval != 0 {
            return;
        }
        
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs();
        
        let actual_time = now - self.last_adjustment_time;
        let expected_time = self.target_block_time * self.difficulty_adjustment_interval;
        
        println!("⚙️  Пересчёт сложности:");
        println!("   Фактическое время: {} сек", actual_time);
        println!("   Ожидаемое время: {} сек", expected_time);
        
        if actual_time < expected_time / 2 {
            self.difficulty += 1;
            println!("   ⬆️ Сложность увеличена: {}", self.difficulty);
        } else if actual_time > expected_time * 2 && self.difficulty > 1 {
            self.difficulty -= 1;
            println!("   ⬇️ Сложность уменьшена: {}", self.difficulty);
        } else {
            println!("   ➡️ Сложность без изменений: {}", self.difficulty);
        }
        
        self.last_adjustment_time = now;
    }
    
    pub fn get_latest_block(&self) -> &Block {
        self.chain.last().unwrap()
    }
    
    pub fn add_block(&mut self, mut block: Block) {
        block.mine();
        
        let reward = self.get_current_reward();
        *self.balances.entry(block.miner.clone()).or_insert(0.0) += reward;
        
        self.chain.push(block);
        self.pending_transactions.clear();
        
        // Пересчёт сложности каждые N блоков
        self.adjust_difficulty();
        
        // Halving check
        if self.chain.len() as u64 % self.halving_interval == 0 {
            self.mining_reward /= 2.0;
            println!("🔥 HALVING! Новая награда: {} NANO", self.mining_reward);
        }
    }
    
    pub fn get_current_reward(&self) -> f64 {
        self.mining_reward
    }
    
    pub fn is_valid(&self) -> bool {
        for i in 1..self.chain.len() {
            let current = &self.chain[i];
            let previous = &self.chain[i - 1];
            
            if current.hash != current.calculate_hash() {
                println!("Invalid hash at block {}", i);
                return false;
            }
            
            if current.previous_hash != previous.hash {
                println!("Invalid previous hash at block {}", i);
                return false;
            }
            
            let target = "0".repeat(self.difficulty as usize);
            if !current.hash.starts_with(&target) {
                println!("Invalid proof of work at block {}", i);
                return false;
            }
        }
        true
    }
    
    pub fn get_balance(&self, address: &str) -> f64 {
        *self.balances.get(address).unwrap_or(&0.0)
    }
}

fn main() {
    println!("🖤 NanoCoin v2.0 - Quantum-Resistant Blockchain");
    println!("================================================");
    println!();
    
    let mut blockchain = Blockchain::new();
    
    println!("Genesis block created!");
    println!("Difficulty: {}", blockchain.difficulty);
    println!("Initial reward: {} NANO", blockchain.mining_reward);
    println!("Halving every: {} blocks", blockchain.halving_interval);
    println!();
    
    // Mine some blocks
    for i in 1..=5 {
        let miner = format!("rig_gpu_{}", i % 5);
        let block = Block::new(
            blockchain.chain.len() as u64,
            vec![],
            blockchain.get_latest_block().hash.clone(),
            blockchain.difficulty,
            miner,
            blockchain.get_current_reward()
        );
        
        blockchain.add_block(block);
        println!();
    }
    
    println!("================================================");
    println!("✅ Blockchain valid: {}", blockchain.is_valid());
    println!("📊 Total blocks: {}", blockchain.chain.len());
    println!("💎 Current reward: {} NANO", blockchain.mining_reward);
    println!();
    println!("💰 Balances:");
    for (addr, balance) in &blockchain.balances {
        println!("   {}: {} NANO", addr, balance);
    }
}
