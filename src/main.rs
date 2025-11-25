// src/main.rs

// Declare the modules defined in lib.rs (or the crate root)
mod transaction; 
mod block;
mod blockchain;

use transaction::{Wallet, Transaction};
use blockchain::Blockchain;

fn main() {
    let mut coin_chain = Blockchain::new();
    
    // --- 1. Setup Wallets ---
    let alice = Wallet::new();
    let bob = Wallet::new();
    let charlie = Wallet::new();
    
    println!("Alice Address: {}", alice.address());
    println!("Bob Address:   {}", bob.address());
    println!("Charlie Address: {}", charlie.address());
    
    println!("\n--- Adding Pending Transactions for Block 1 ---");
    
    let mut tx1 = Transaction::new(alice.address(), bob.address(), 10);

    let sig1 = alice.sign_transaction(&tx1);
    tx1.update_signature(sig1);
    println!("TX1 (Alice->Bob) signed. Signature added.");
    coin_chain.add_transaction(tx1);


    let mut tx2 = Transaction::new(bob.address(), charlie.address(), 5);

    let sig2 = bob.sign_transaction(&tx2);
    tx2.update_signature(sig2); 
    println!("TX2 (Bob->Charlie) signed. Signature added.");
    coin_chain.add_transaction(tx2);


    println!("\n--- Mining Block 1 ---");
    coin_chain.mine_block();


    println!("\n--- Adding Pending Transactions for Block 2 ---");
    

    let mut tx3 = Transaction::new(charlie.address(), alice.address(), 2);

    let sig3 = charlie.sign_transaction(&tx3);
    tx3.update_signature(sig3);
    println!("TX3 (Charlie->Alice) signed. Signature added.");
    coin_chain.add_transaction(tx3);
    

    println!("\n--- Mining Block 2 ---");
    coin_chain.mine_block();

    coin_chain.display_chain();
    coin_chain.verify_chain();
}