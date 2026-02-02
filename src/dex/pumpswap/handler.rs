use std::sync::Arc;

use solana_sdk::{
    pubkey::Pubkey,
    signature::{Keypair, Signature},
};

use crate::{
    config::{
        config::{get_env_configuration, EnvConfiguration},
        constants::SOL_DECIMALS,
    },
    infra::{layouts::TokenInfo, subscriber::Route},
    rpc::{
        client::RPCClients,
        validators::{jito_send_tx, send_and_confirm_tx},
    },
};

use super::{
    transactions::{buy_pumpswap_tx, sell_pumpswap_tx},
    utils::get_pumpswap_slippage,
};

pub async fn handle_pumpswap_buy(
    amount_in: f64,
    env_configuration: EnvConfiguration,
    keypair: &Keypair,
    keypair_wsol_account: Pubkey,
    new_buy: bool,
    operation_id: &str,
    priority_fee: f64,
    route: Option<Route>,
    rpc_clients: Arc<RPCClients>,
    slippage: f64,
    tip_fee: f64,
    token_info: &TokenInfo,
) -> anyhow::Result<Signature> {
    let amount_in_lamported = (amount_in * 10_f64.powf(SOL_DECIMALS as f64)) as u64;

    let amount_out = get_pumpswap_slippage(
        amount_in,
        env_configuration,
        operation_id,
        rpc_clients.helius.clone(),
        slippage,
        token_info,
    )
    .await?;

    let amount_out_with_decimals =
        (amount_out * 10_f64.powf(token_info.token_decimals as f64)) as u64;

    let mut transaction_pumpfun_buy = buy_pumpswap_tx(
        amount_in_lamported,
        amount_out_with_decimals,
        &keypair,
        keypair_wsol_account,
        new_buy,
        priority_fee,
        &token_info,
    )?;

    match route {
        Some(Route::jito) => {
            println!("Sending Jito Transaction");
            let sig =
                jito_send_tx(&rpc_clients, &mut transaction_pumpfun_buy, keypair, tip_fee).await?;

            Ok(sig)
        }
        _ => {
            println!("Sending Helius Transaction");
            let sig =
                send_and_confirm_tx(&rpc_clients.helius, transaction_pumpfun_buy, keypair).await?;

            Ok(sig)
        }
    }
}

pub async fn handle_pumpswap_sell(
    amount_in: f64,
    keypair: &Keypair,
    keypair_wsol_account: Pubkey,
    priority_fee: f64,
    route: Option<Route>,
    rpc_clients: Arc<RPCClients>,
    slippage: f64,
    tip_fee: f64,
    token_info: &TokenInfo,
) -> anyhow::Result<Signature> {
    let amount_in_lamported = (amount_in * 10_f64.powf(token_info.token_decimals as f64)) as u64;

    let amount_out = 10000;

    let mut transaction_pumpfun_buy = sell_pumpswap_tx(
        amount_in_lamported,
        amount_out,
        &keypair,
        keypair_wsol_account,
        priority_fee,
        token_info,
    )?;

    match route {
        Some(Route::jito) => {
            println!("Sending Jito Transaction");
            let sig =
                jito_send_tx(&rpc_clients, &mut transaction_pumpfun_buy, keypair, tip_fee).await?;

            Ok(sig)
        }
        _ => {
            println!("Sending Helius Transaction");
            let sig =
                send_and_confirm_tx(&rpc_clients.helius, transaction_pumpfun_buy, keypair).await?;

            Ok(sig)
        }
    }
}
