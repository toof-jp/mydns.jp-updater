use std::collections::HashMap;
use std::env;

fn get_env(name: &str) -> Result<String, String> {
    env::var(name).map_err(|_| format!("{} is not set", name))
}

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {}", err);
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let master_id = get_env("MASTER_ID")?;
    let password = get_env("PASSWORD")?;
    let ipv4addr = get_env("IPV4ADDR")?;

    let mut params = HashMap::new();
    params.insert("MID", master_id);
    params.insert("PWD", password);
    params.insert("IPV4ADDR", ipv4addr);

    let client = reqwest::blocking::Client::builder()
        .user_agent("github.com/toof-jp/mydns.jp-updater")
        .build()?;

    let request = client
        .post("https://www.mydns.jp/directip.html")
        .form(&params)
        .build()?;

    let response = client.execute(request)?;

    if !response.status().is_success() {
        return Err(format!("mydns.jp responded with status {}", response.status()).into());
    }

    let status = response.status();

    println!("Update request sent successfully (status {}).", status);

    Ok(())
}
