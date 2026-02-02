use std::sync::Arc;

use crusty_crab_v3::{
    config::config::get_env_configuration, infra::subscriber::subscribe_to_trades,
    rpc::client::create_rpc_clients,
};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenv::dotenv().ok();

    println!("🦀");

    let rpc_clients = create_rpc_clients()?;

    let env_configuration = get_env_configuration();

    subscribe_to_trades(Arc::new(rpc_clients), env_configuration).await?;

    Ok(())
}
