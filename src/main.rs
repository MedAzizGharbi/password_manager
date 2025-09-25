use clap::Parser;
use std::fs;
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    command: String,
}
fn main() {
    let args = Args::parse();
    match args.command.as_str() {
        "init" => create_vault(),
        "add" => println!("Hello from init"),
        "list" => println!("Hello from init"),
        "get" => println!("Hello from init"),
        "generate" => println!("Hello from init"),
        _ => println!("Wiw"),
    }
}
fn create_vault() {
    let result = fs::metadata("vault.json");
    match result {
        Ok(_) => {
            println!("Vault exists");
        }
        Err(e) => {
            if e.kind() == std::io::ErrorKind::NotFound {
                println!("Vault doesnt exist yet");
                println!("Creating a new one");
                println!("Please a master password : ");
                let password = rpassword::read_password().unwrap();
                println!("Please provide the password again : ");
                let password1 = rpassword::read_password().unwrap();
                if password == password1 {}
            }
        }
    }
}
