use std::{env, sync::Arc};

use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::commitment_config::CommitmentConfig;

pub struct RPCClients {
    pub helius: Arc<RpcClient>,
    pub jito_world: Arc<RpcClient>,
    pub jito_amsterdam: Arc<RpcClient>,
    pub jito_frankfurt: Arc<RpcClient>,
    pub jito_newyork: Arc<RpcClient>,
    pub jito_tokyo: Arc<RpcClient>,
    pub jito_saltlake: Arc<RpcClient>,
}

pub fn create_rpc_client(
    rpc_url: String,
    commitment: CommitmentConfig,
) -> anyhow::Result<Arc<RpcClient>> {
    Ok(Arc::new(RpcClient::new_with_commitment(
        rpc_url, commitment,
    )))
}

pub fn create_rpc_clients() -> anyhow::Result<RPCClients> {
    // Get RPC url from .env
    let env_helius = env::var("HELIUS_RPC").expect("HELIUS_RPC must be set");

    let helius = create_rpc_client(env_helius, CommitmentConfig::confirmed())?;

    let jito_world = create_rpc_client(
        "https://mainnet.block-engine.jito.wtf/api/v1/transactions?bundleOnly=true".to_string(),
        CommitmentConfig::confirmed(),
    )?;

    let jito_amsterdam = create_rpc_client(
        "https://amsterdam.mainnet.block-engine.jito.wtf/api/v1/transactions?bundleOnly=true"
            .to_string(),
        CommitmentConfig::confirmed(),
    )?;

    let jito_frankfurt = create_rpc_client(
        "https://frankfurt.mainnet.block-engine.jito.wtf/api/v1/transactions?bundleOnly=true"
            .to_string(),
        CommitmentConfig::confirmed(),
    )?;

    let jito_newyork = create_rpc_client(
        "https://ny.mainnet.block-engine.jito.wtf/api/v1/transactions?bundleOnly=true".to_string(),
        CommitmentConfig::confirmed(),
    )?;

    let jito_tokyo = create_rpc_client(
        "https://tokyo.mainnet.block-engine.jito.wtf/api/v1/transactions?bundleOnly=true"
            .to_string(),
        CommitmentConfig::confirmed(),
    )?;

    let jito_saltlake = create_rpc_client(
        "https://slc.mainnet.block-engine.jito.wtf/api/v1/transactions?bundleOnly=true".to_string(),
        CommitmentConfig::confirmed(),
    )?;

    Ok(RPCClients {
        helius,
        jito_world,
        jito_amsterdam,
        jito_frankfurt,
        jito_newyork,
        jito_tokyo,
        jito_saltlake,
    })
}
