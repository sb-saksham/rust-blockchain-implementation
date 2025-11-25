use crate::transaction::Transaction;
use k256::sha2::{Digest, Sha256};

pub struct Block {
    pub index: u32,
    pub timestamp: usize,
    pub data: Vec<Transaction>, 
    pub previous_hash: String,
    pub current_hash: String,
    pub nonce: u32,
}

impl Block {
    pub fn new(index: u32, timestamp: usize, data: Vec<Transaction>, previous_hash: String, nonce: u32) -> Block {
        Block{
            index,
            timestamp,
            data,
            previous_hash,
            current_hash: String::new(),
            nonce
        }
    }

    pub fn calculate_hash(&self, nonce: u32) -> String {
        let data_to_hash = format!(
            "{}{}{}{}{:?}",
            self.index,
            self.timestamp,
            self.previous_hash,
            nonce,
            serde_json::to_string(&self.data).expect("Failed to serialize block data")        
        );
        let mut hasher = Sha256::new();
        hasher.update(data_to_hash);
        let hash_bytes = hasher.finalize();
        hex::encode(hash_bytes)
    }

    pub fn mine(&self) -> (u32, String) {
        let mut nonce: u32 = 0;
        let mut proof: String;

        loop {
            proof = self.calculate_hash(nonce);
            if Self::valid_proof(&proof) {
                println!("Block mined! Nonce: {}, Hash: {}", nonce, proof);
                return (nonce, proof);
            }
            nonce += 1;
        }
    }

    fn valid_proof(proof: &str) -> bool {
        let target = "f".repeat(2);
        proof.starts_with(&target)
    }

    pub fn verify_block(&self) -> bool {
        if !Self::valid_proof(&self.current_hash) {
            println!("Verification Failed: Hash '{}' does not meet difficulty target.", self.current_hash);
            return false;
        }

        let recalculated_hash = self.calculate_hash(self.nonce);

        if recalculated_hash != self.current_hash {
            println!("Verification Failed: Stored hash does not match recalculated hash.");
            return false;
        }
        for (i, tx) in self.data.iter().enumerate() {
            if tx.signature.is_empty() {
                println!("Verification Failed: Transaction {} is missing a signature.", i);
                return false;
            }
            if !tx.verify(&tx.sender) {
                println!("Verification Failed: Transaction {} signature is invalid.", i);
                return false;
            }
        }
        true
    }
}