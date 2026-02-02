use std::sync::Arc;

use borsh::BorshDeserialize;
use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::{commitment_config::CommitmentConfig, pubkey::Pubkey};

use crate::{
    config::constants::SOL_DECIMALS, dex::pumpfun::layouts::BondingCurveLayoutPF,
    infra::layouts::TokenInfo,
};

// Temporal way to calculate the price till we index the price directly.
// So we can reduce in a 1 RPC Call the Speed.
pub async fn pumpfun_get_amounts_out(
    amount_in: f64,
    bc_pk: &Pubkey,
    client: &Arc<RpcClient>,
    slippage: f64,
    token_info: &TokenInfo,
) -> anyhow::Result<u64> {
    let bc_info = client
        .get_account_with_commitment(bc_pk, CommitmentConfig::processed())
        .await
        .expect("Error on Bonding Curve Info RPC Call");

    let bc_decoded = BondingCurveLayoutPF::deserialize(&mut &bc_info.value.unwrap().data[8..])
        .expect("Error while desearialazing Bonding Curve Info");

    let price =
        (bc_decoded.virtual_sol_reserves / 1_000) as f64 / bc_decoded.virtual_token_reserves as f64;

    let amounts_out = amount_in / price;
    let slippage_tokens = amounts_out * slippage;
    let amounts_out_with_slippage = amounts_out - slippage_tokens;

    let amount_out_lamported =
        (amounts_out_with_slippage * 10_f64.powf(token_info.token_decimals as f64)) as u64;

    Ok(amount_out_lamported)
}

pub async fn pumpfun_get_amounts_out_sell(
    amount_in: f64,
    bc_pk: &Pubkey,
    client: &Arc<RpcClient>,
    slippage: f64,
) -> anyhow::Result<u64> {
    let bc_info = client
        .get_account_with_commitment(bc_pk, CommitmentConfig::processed())
        .await
        .expect("Error on Bonding Curve Info RPC Call");

    let bc_decoded = BondingCurveLayoutPF::deserialize(&mut &bc_info.value.unwrap().data[8..])
        .expect("Error while desearialazing Bonding Curve Info");

    let price =
        (bc_decoded.virtual_sol_reserves / 1_000) as f64 / bc_decoded.virtual_token_reserves as f64;

    let amounts_out = amount_in * price;
    let slippage_tokens = amounts_out * slippage;
    let amounts_out_with_slippage = amounts_out - slippage_tokens;

    let amount_out_lamported =
        (amounts_out_with_slippage * 10_f64.powf(SOL_DECIMALS as f64)) as u64;

    Ok(amount_out_lamported)
}
