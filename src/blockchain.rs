use crate::block::Block;
use crate::transaction::Transaction;

pub struct Blockchain{
    blocks: Vec<Block>,
    pending_transactions: Vec<Transaction>
}

impl Blockchain{
    pub fn new() -> Self {
        let mut chain = Blockchain {
            blocks: Vec::new(),
            pending_transactions: Vec::new(),
        };
        // The chain must start with a Genesis Block (index 0, no previous hash)
        chain.create_genesis_block();
        chain
    }

    fn create_genesis_block(&mut self) {
        let timestamp = 12;
        let mut genesis_block = Block::new(
            0,
            timestamp,
            vec![],
            "ff".repeat(10),
            0
        );
        let (nonce, hash) = genesis_block.mine();
        genesis_block.nonce = nonce;
        genesis_block.current_hash = hash;
        self.blocks.push(genesis_block);
    }

    pub fn get_last_block(&self) -> &Block{
        self.blocks.last().expect("Genesis Block not made!")
    }
    pub fn add_transaction(&mut self, transaction: Transaction){
        self.pending_transactions.push(transaction);
    }
    pub fn mine_block(&mut self){
        let previous_block = self.get_last_block();
        let new_index = previous_block.index + 1;
        let previous_hash = previous_block.current_hash.clone();
        let timestamp: usize = 12;
        let transactions_to_mine: Vec<Transaction> = self.pending_transactions.drain(..).collect();
        let mut new_block = Block::new(
            new_index, 
            timestamp, 
            transactions_to_mine, 
            previous_hash, 
            0
        );

        let (nonce, hash) = new_block.mine();

        new_block.nonce = nonce;
        new_block.current_hash = hash;
        
        self.blocks.push(new_block);
        println!("Block #{} added to the chain.", new_index);
    }
    pub fn verify_chain(&self) -> bool {
        for i in 1..self.blocks.len() {
            let current_block = &self.blocks[i];
            let previous_block = &self.blocks[i - 1];

            println!("\nVerifying Block #{}", current_block.index);

            if !current_block.verify_block() {
                println!("Chain Invalid: Block #{} failed internal verification.", current_block.index);
                return false;
            }
            if current_block.previous_hash != previous_block.current_hash {
                println!("Chain Invalid: Hash linkage broken at Block #{}.", current_block.index);
                println!("   Expected previous_hash: {}", previous_block.current_hash);
                println!("   Found previous_hash:    {}", current_block.previous_hash);
                return false;
            }
        }
        println!("\nEntire Blockchain is valid!");
        true
    }
    pub fn display_chain(&self) {
        println!("\n--- BLOCKCHAIN DISPLAY ---");
        for block in &self.blocks {
            println!("Index: {}", block.index);
            println!("Timestamp: {}", block.timestamp);
            println!("Nonce: {}", block.nonce);
            println!("Previous Hash: {}", block.previous_hash);
            println!("Current Hash: {}", block.current_hash);
            println!("Transactions (Count): {}", block.data.len());
            if let Some(tx) = block.data.first() {
                println!("  -> First Transaction Hash: {}", tx.hash);
            }
            println!("--------------------------");
        }
    }
}