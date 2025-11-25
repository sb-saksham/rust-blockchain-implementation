use k256::ecdsa::{
        Signature, SigningKey, VerifyingKey, signature::{Signer, SignerMut, Verifier}};
use hex;
use k256::sha2::{Digest, Sha256};
use rand_core::OsRng;
use serde::{Serialize};


pub struct Wallet{
    pub private_key: SigningKey,
    pub public_key: VerifyingKey
}

impl Wallet{
    pub fn new() -> Self{
        let private_key = SigningKey::random(&mut OsRng);
        let public_key = *private_key.verifying_key();
        Wallet{
            private_key,
            public_key
        }
    }
    pub fn address(&self) -> String{
        hex::encode(self.public_key.to_sec1_bytes())
    }
    pub fn sign_transaction(&self, tx: &Transaction) -> Vec<u8>{
        let hash_bytes = tx.hash.as_bytes();
        let signature: Signature = self.private_key.sign(hash_bytes);
        signature.to_vec()
    }
}

#[derive(Serialize)]
pub struct Transaction {
    pub sender: String,
    pub recipient: String,
    pub amount: u64,
    pub timestamp: i64,
    pub hash: String,
    pub signature: Vec<u8>
}


impl Transaction{
    pub fn new(sender: String, recipient: String, amount: u64) -> Self {
        let mut tx = Transaction { 
            sender, 
            recipient, 
            amount, 
            timestamp: chrono::Utc::now().timestamp(), 
            hash: String::new(), 
            signature: Vec::new() 
        };
        tx.hash = tx.calculate_hash();
        tx
    }
    pub fn calculate_hash(&self) -> String{
        let data = format!(
            "{}{}{}{}",
            self.sender,
            self.recipient,
            self.amount,
            self.timestamp
        );
        let mut hasher = Sha256::new();
        hasher.update(data);
        let hash_bytes = hasher.finalize();
        hex::encode(hash_bytes)
    }
    pub fn update_signature(&mut self, signature: Vec<u8>) {
        self.signature = signature;
    }
    pub fn verify(&self, public_key_hex: &str) -> bool {
        let pk_bytes = match hex::decode(public_key_hex){
            Ok(b) => b,
            Err(_) => return false
        };
        let verifying_key = match VerifyingKey::from_sec1_bytes(&pk_bytes) {
            Ok(vk) => vk,
            Err(_) => return false
        };
        let signature_obj = match Signature::from_slice(&self.signature) {
            Ok(sig) => sig,
            Err(_) => return false,
        };
        let hash_bytes = self.hash.as_bytes();
        let is_valid = verifying_key.verify(hash_bytes, &signature_obj).is_ok();
        is_valid

    }
}
