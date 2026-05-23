use std::time::{SystemTime, UNIX_EPOCH};

fn main() {
    println!("=== Hackerocked Rust Crypto Tool ===");
    
    let chars = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#$%^&*";
    let mut password = String::new();
    
    let mut seed = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos() as usize;

    for _ in 0..16 {
        seed = seed.wrapping_mul(1103515245).wrapping_add(12345);
        let idx = (seed / 65536) % chars.len();
        password.push(chars.chars().nth(idx).unwrap());
    }

    println!("[+] Generated Secure Key: {}", password);
}
