use std::sync::Arc;

use solana_sdk::{signature::Keypair, signature::Signature};

use crate::{
    config::constants::SOL_DECIMALS,
    dex::pumpfun::{
        transactions::{buy_pumpfun_tx, sell_pumpfun_tx},
        utils::{pumpfun_get_amounts_out, pumpfun_get_amounts_out_sell},
    },
    infra::{layouts::TokenInfo, subscriber::Route},
    rpc::client::RPCClients,
    rpc::validators::{jito_send_tx, send_and_confirm_tx},
};

pub async fn handle_pumpfun_buy(
    amount_in: f64,
    route: Option<Route>,
    rpc_clients: Arc<RPCClients>,
    priority_fee: f64,
    keypair: &Keypair,
    new_buy: bool,
    slippage: f64,
    tip_fee: f64,
    token_info: &TokenInfo,
) -> anyhow::Result<Signature> {
    let amount_in_lamported = (amount_in * 10_f64.powf(SOL_DECIMALS as f64)) as u64;

    let amount_out = pumpfun_get_amounts_out(
        amount_in,
        &token_info.bc_pk.unwrap(),
        &rpc_clients.helius,
        slippage,
        token_info,
    )
    .await
    .expect(&format!(
        "Failed calculating pumpfun slippage,
        token: {:?}/{:?}/{:?}",
        token_info.token_name, token_info.token_symbol, token_info.token_address
    ));

    let mut transaction_pumpfun_buy = buy_pumpfun_tx(
        amount_in_lamported,
        amount_out,
        priority_fee,
        &keypair,
        new_buy,
        token_info,
    )?;

    match route {
        Some(Route::jito) => {
            println!(
                "Sending Jito Transaction for {:?}/{:?}",
                token_info.token_name, token_info.token_symbol
            );
            let sig =
                jito_send_tx(&rpc_clients, &mut transaction_pumpfun_buy, keypair, tip_fee).await?;

            Ok(sig)
        }
        _ => {
            println!(
                "Sending Helius Transaction for {:?}/{:?}",
                token_info.token_name, token_info.token_symbol
            );
            let sig =
                send_and_confirm_tx(&rpc_clients.helius, transaction_pumpfun_buy, keypair).await?;

            Ok(sig)
        }
    }
}

pub async fn handle_pumpfun_sell(
    amount_in: f64,
    route: Option<Route>,
    rpc_clients: Arc<RPCClients>,
    priority_fee: f64,
    keypair: &Keypair,
    slippage: f64,
    tip_fee: f64,
    token_info: &TokenInfo,
) -> anyhow::Result<Signature> {
    let amount_in_lamported = (amount_in * 10_f64.powf(token_info.token_decimals as f64)) as u64;

    let amount_out = pumpfun_get_amounts_out_sell(
        amount_in,
        &token_info.bc_pk.unwrap(),
        &rpc_clients.helius,
        slippage,
    )
    .await
    .expect(&format!(
        "Failed calculating pumpfun slippage,
            token: {:?}/{:?}/{:?}",
        token_info.token_name, token_info.token_symbol, token_info.token_address
    ));

    let mut transaction_pumpfun_buy = sell_pumpfun_tx(
        amount_in_lamported,
        amount_out,
        priority_fee,
        &keypair,
        token_info,
    )?;

    match route {
        Some(Route::jito) => {
            println!(
                "Sending Jito Transaction for {:?}/{:?}",
                token_info.token_name, token_info.token_symbol
            );
            let sig =
                jito_send_tx(&rpc_clients, &mut transaction_pumpfun_buy, keypair, tip_fee).await?;

            Ok(sig)
        }
        _ => {
            println!(
                "Sending Helius Transaction for {:?}/{:?}",
                token_info.token_name, token_info.token_symbol
            );
            let sig =
                send_and_confirm_tx(&rpc_clients.helius, transaction_pumpfun_buy, keypair).await?;

            Ok(sig)
        }
    }
}
