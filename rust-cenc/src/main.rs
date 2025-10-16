use cipherstash_client::{ZeroKMSConfig, config::EnvSource};
use rust_cenc::Cpix;

// To run this example, run `cargo run`
#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load env
    dotenv::from_filename("../.env").ok();
    tracing_subscriber::fmt::init();

    // Get a ZeroKMS client using environment variables for configuration
    let client = ZeroKMSConfig::builder()
        .add_source(EnvSource::new())
        .build_with_client_key()?
        .create_client();

    let data = tokio::fs::read_to_string("../output.json").await?;
    // Load the CPIX structure from the JSON file
    let cpix: Cpix = serde_json::from_str(&data)?;

    // Decrypt all the keys in the CPIX structure
    let keys = cpix.unseal_all(&client).await?;
    for key in keys {
        println!("Decrypted key: {:?}", key);
    }

    Ok(())
}
