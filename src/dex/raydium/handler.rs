use std::sync::Arc;

use solana_sdk::{
    hash::Hash,
    pubkey::Pubkey,
    signature::{Keypair, Signature},
};

use crate::{
    config::constants::SOL_DECIMALS,
    dex::raydium::{
        transactions::{buy_raydium_tx, sell_raydium_tx},
        utils::{get_slippage, SwapType},
    },
    infra::{layouts::TokenInfo, subscriber::Route},
    rpc::client::RPCClients,
    rpc::validators::{jito_send_tx, send_and_confirm_tx},
};

pub async fn handle_raydium_buy(
    amount_in: f64,
    route: Option<Route>,
    rpc_clients: Arc<RPCClients>,
    priority_fee: f64,
    keypair: &Keypair,
    keypair_wsol_account: Pubkey,
    new_buy: bool,
    slippage: f64,
    tip_fee: f64,
    token_info: &TokenInfo,
) -> anyhow::Result<Signature> {
    let amount_in_lamported = (amount_in * 10_f64.powf(SOL_DECIMALS as f64)) as u64;

    let raydium_amount_out = get_slippage(
        amount_in,
        &rpc_clients.helius,
        slippage,
        SwapType::Buy,
        token_info,
    )
    .await?;

    let mut transaction_raydium = buy_raydium_tx(
        amount_in_lamported,
        raydium_amount_out,
        priority_fee,
        &keypair,
        keypair_wsol_account,
        new_buy,
        token_info,
    )?;

    match route {
        Some(Route::jito) => {
            println!("Sending Jito Transaction");
            let sig =
                jito_send_tx(&rpc_clients, &mut transaction_raydium, keypair, tip_fee).await?;

            Ok(sig)
        }
        _ => {
            println!("Sending Helius Transaction");
            let sig =
                send_and_confirm_tx(&rpc_clients.helius, transaction_raydium, keypair).await?;

            Ok(sig)
        }
    }
}

pub async fn handle_raydium_sell(
    amount_in: f64,
    route: Option<Route>,
    rpc_clients: Arc<RPCClients>,
    priority_fee: f64,
    keypair: &Keypair,
    keypair_wsol_account: Pubkey,
    slippage: f64,
    tip_fee: f64,
    token_info: &TokenInfo,
) -> anyhow::Result<Signature> {
    let amount_in_lamported = (amount_in * 10_f64.powf(token_info.token_decimals as f64)) as u64;

    let raydium_amount_out = get_slippage(
        amount_in,
        &rpc_clients.helius,
        slippage,
        SwapType::Sell,
        token_info,
    )
    .await?;

    let mut transaction_raydium = sell_raydium_tx(
        amount_in_lamported,
        raydium_amount_out,
        priority_fee,
        &keypair,
        &keypair_wsol_account,
        token_info,
    )?;

    match route {
        Some(Route::jito) => {
            println!("Sending Jito Transaction");
            let sig =
                jito_send_tx(&rpc_clients, &mut transaction_raydium, keypair, tip_fee).await?;

            Ok(sig)
        }
        _ => {
            println!("Sending Helius Transaction");
            let sig =
                send_and_confirm_tx(&rpc_clients.helius, transaction_raydium, keypair).await?;

            Ok(sig)
        }
    }
}
