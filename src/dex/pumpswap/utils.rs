use std::sync::Arc;

use borsh::{BorshDeserialize, BorshSerialize};
use serde::Deserialize;
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::{commitment_config::CommitmentConfig, pubkey::Pubkey};

use crate::{config::config::EnvConfiguration, infra::layouts::TokenInfo};

pub async fn get_pumpswap_slippage(
    amount_in: f64,
    env_configuration: EnvConfiguration,
    operation_id: &str,
    rpc_client: Arc<RpcClient>,
    slippage: f64,
    token_info: &TokenInfo,
) -> anyhow::Result<f64> {
    let client = reqwest::Client::new();

    let response = client
        .get(format!(
            "{}/price/{}",
            env_configuration.swap_api_url, token_info.token_address
        ))
        .header("x-op-id", operation_id)
        .send()
        .await?;

    let (pbtr, pqtr) = if response.status().is_success() {
        // Parse the JSON response
        let price_data: PriceResponse = response.json().await?;

        println!("Price data: {:?}", price_data);

        // Return just the price_in_wsol value
        (price_data.price_in_wsol, price_data.price_in_wsol)
    } else {
        let lp_in_balance =
            get_lp_balance(&rpc_client, token_info.pool_quote_token_account.unwrap(), 9).await?;

        let lp_out_balance =
            get_lp_balance(&rpc_client, token_info.pool_base_token_account.unwrap(), 6).await?;

        (lp_in_balance, lp_out_balance)
    };

    let min_amount_out = get_min_amount_out(amount_in, pbtr, pqtr, slippage);

    Ok(min_amount_out)
}

#[derive(Debug, BorshSerialize, BorshDeserialize, Deserialize)]
struct PriceResponse {
    token: String,
    price_in_wsol: f64,
    timestamp: u64,
}

pub async fn get_lp_balance(
    client: &Arc<RpcClient>,
    pubkey: Pubkey,
    decimals: u8,
) -> anyhow::Result<f64> {
    let balance = client
        .get_token_account_balance_with_commitment(&pubkey, CommitmentConfig::processed())
        .await?;

    let raw_balance = balance.value.amount.parse::<u64>().unwrap_or(0);
    // Convert to decimal by dividing by 10^decimals
    let balance_result = raw_balance as f64 / 10_f64.powi(decimals as i32);

    Ok(balance_result)
}

// Given an input amount of an asset and pair reserves, returns the maximum output amount of the other asset
pub fn get_max_amount_out(amount_in: f64, reserve_in: f64, reserve_out: f64) -> f64 {
    // Use constant pool product formula: k = x * y
    // (x + Δx_with_fee) * (y - Δy) = x * y
    // Solve for Δy = amount_out
    amount_in * reserve_out / (reserve_in + amount_in)
}

/// Get the minimum amount out to prevent sandwich attacks.
pub fn get_min_amount_out(amount_in: f64, reserve_in: f64, reserve_out: f64, slippage: f64) -> f64 {
    let max_amount_out = get_max_amount_out(amount_in, reserve_in, reserve_out);
    // Apply slippage tolerance
    max_amount_out - (max_amount_out * slippage)
}
