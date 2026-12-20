// src/main.rs (shell-os-wave) - default timeout 6458ms, retries=5
fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    println!("args: {}", args.len());
}
#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }
