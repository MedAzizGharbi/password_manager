use crate::crypto::generate_salt;
use crate::vault::{KdfInfo, Vault};
use rpassword;
use std::fs;

pub fn init_vault() {
    match fs::metadata("vault.json") {
        Ok(_) => println!("Vault exists"),
        Err(e) => {
            if e.kind() == std::io::ErrorKind::NotFound {
                println!("Vault doesn't exist yet. Creating a new one...");

                // Master password
                println!("Enter a master password:");
                let password = rpassword::read_password().unwrap();
                println!("Confirm the password:");
                let password_confirm = rpassword::read_password().unwrap();

                if password != password_confirm {
                    eprintln!("Passwords don't match!");
                    return;
                }

                // Salt
                let salt = generate_salt();

                // KDF info
                let kdf = KdfInfo {
                    algorithm: String::from("argon2id"),
                    salt,
                    time_cost: 3,
                    memory_cost: 131072,
                    parallelism: 1,
                };

                // Vault struct
                let vault = Vault {
                    version: 1,
                    kdf,
                    entries: vec![],
                };

                vault.save("vault.json");
                println!("Vault created successfully!");
            } else {
                eprintln!("Error accessing vault file: {}", e);
            }
        }
    }
}

// Placeholder functions
pub fn add_entry() {
    println!("Add entry command");
}

pub fn list_entries() {
    println!("List entries command");
}

pub fn get_entry() {
    println!("Get entry command");
}

pub fn generate_password() {
    println!("Generate password command");
}
