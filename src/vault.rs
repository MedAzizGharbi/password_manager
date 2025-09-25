use serde::{Deserialize, Serialize};
use std::fs;

// Structs
#[derive(Serialize, Deserialize)]
pub struct Vault {
    pub version: u32,
    pub kdf: KdfInfo,
    pub entries: Vec<Entry>,
}
#[derive(Serialize, Deserialize)]
pub struct KdfInfo {
    pub algorithm: String,
    pub salt: String,
    pub time_cost: u32,
    pub memory_cost: u32,
    pub parallelism: u32,
}
#[derive(Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub site: String,
    pub username: String,
    pub nonce: String,
    pub ciphertext: String,
    pub created_at: String,
    pub updated_at: String,
    pub notes: String,
}

impl Vault {
    pub fn save(&self, path: &str) {
        let file = fs::File::create(path).expect("Failed to create vault file");
        serde_json::to_writer_pretty(file, self).expect("Failed to write vault");
    }

    pub fn load(path: &str) -> Self {
        let file = fs::File::open(path).expect("Vault file not found");
        serde_json::from_reader(file).expect("Failed to parse vault")
    }
}
