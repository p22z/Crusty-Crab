use std::sync::Arc;

use solana_client::{client_error::ClientError, nonblocking::rpc_client::RpcClient};
use solana_sdk::{commitment_config::CommitmentConfig, pubkey::Pubkey};

use crate::{
    config::constants::{RAYDIUM_SWAP_FEE, SOL_DECIMALS},
    infra::layouts::TokenInfo,
};

pub enum SwapType {
    Buy,
    Sell,
}
// Given an input amount of an asset and pair reserves, returns the maximum output amount of the other asset
pub fn get_max_amount_out(amount_in: f64, reserve_in: f64, reserve_out: f64) -> f64 {
    // Calculate amount after fee (9975/10000 = 0.25% fee)
    let amount_in_with_fee = amount_in * RAYDIUM_SWAP_FEE / 10000.0;

    // Use constant pool product formula: k = x * y
    // (x + Δx_with_fee) * (y - Δy) = x * y
    // Solve for Δy = amount_out
    amount_in_with_fee * reserve_out / (reserve_in + amount_in_with_fee)
}

/// Get the minimum amount out to prevent sandwich attacks.
pub fn get_min_amount_out(amount_in: f64, reserve_in: f64, reserve_out: f64, slippage: f64) -> f64 {
    let max_amount_out = get_max_amount_out(amount_in, reserve_in, reserve_out);
    // Apply slippage tolerance
    max_amount_out - (max_amount_out * slippage)
}

// Get the balance of a lp Account
pub async fn get_lp_balance(
    client: &Arc<RpcClient>,
    pubkey: Pubkey,
    decimals: u8,
) -> Result<f64, ClientError> {
    let balance = client
        .get_token_account_balance_with_commitment(&pubkey, CommitmentConfig::processed())
        .await?;
    let raw_balance = balance.value.amount.parse::<u64>().unwrap_or(0);

    // Convert to decimal by dividing by 10^decimals
    let balance_result = raw_balance as f64 / 10_f64.powi(decimals as i32);

    Ok(balance_result)
}

pub async fn get_slippage(
    amount_in: f64,
    client: &Arc<RpcClient>,
    slippage: f64,
    swap_type: SwapType,
    token_info: &TokenInfo,
) -> Result<u64, ClientError> {
    let (wsol_pool, spl_pool) = match token_info.is_pc_wsol {
        Some(true) => {
            let wsol_pool = token_info.pool_pc.unwrap();
            let spl_pool = token_info.pool_coin.unwrap();
            (wsol_pool, spl_pool)
        }
        Some(false) => {
            let wsol_pool = token_info.pool_coin.unwrap();
            let spl_pool = token_info.pool_pc.unwrap();
            (wsol_pool, spl_pool)
        }
        None => {
            return Err(ClientError::from(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "Token is not in Raydium",
            )))
        }
    };

    let min_amount_out_u64 = match swap_type {
        SwapType::Buy => {
            let lp_in_balance = get_lp_balance(client, wsol_pool, SOL_DECIMALS).await?;

            let lp_out_balance =
                get_lp_balance(client, spl_pool, token_info.token_decimals).await?;

            let min_amount_out =
                get_min_amount_out(amount_in, lp_in_balance, lp_out_balance, slippage);

            let min_amount_out_u64 =
                (min_amount_out * 10_f64.powi(token_info.token_decimals as i32)).round() as u64;

            min_amount_out_u64
        }
        SwapType::Sell => {
            let lp_out_balance = get_lp_balance(client, wsol_pool, SOL_DECIMALS).await?;

            let lp_in_balance = get_lp_balance(client, spl_pool, token_info.token_decimals).await?;

            let min_amount_out =
                get_min_amount_out(amount_in, lp_in_balance, lp_out_balance, slippage);
            let min_amount_out_u64 =
                (min_amount_out * 10_f64.powi(SOL_DECIMALS as i32)).round() as u64;

            min_amount_out_u64
        }
    };
    Ok(min_amount_out_u64)
}
