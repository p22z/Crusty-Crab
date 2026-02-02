use std::sync::Arc;

use solana_sdk::{pubkey::Pubkey, signature::Keypair};

use crate::{
    config::config::EnvConfiguration,
    dex::{
        pumpfun::handler::{handle_pumpfun_buy, handle_pumpfun_sell},
        pumpswap::handler::{handle_pumpswap_buy, handle_pumpswap_sell},
        raydium::handler::{handle_raydium_buy, handle_raydium_sell},
    },
    infra::{
        api::{get_metadata_api, DexAgreggator},
        layouts::TokenInfo,
        subscriber::Route,
    },
    rpc::client::RPCClients,
};

pub async fn buy(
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
    token_out: &str,
) -> anyhow::Result<String> {
    let data = get_metadata_api(env_configuration, &operation_id, &token_out)
        .await
        .expect(&format!(
            "Error on Getting Metadata Api for {:?},
            operation_id: {:?}",
            token_out, operation_id
        ));

    let token_info: TokenInfo = data.to_token_info().expect(&format!(
        "Error Transforming Api info to Token Info for {:?}/{:?}, 
        address: {:?}, 
        operation_id: {:?}",
        data.name, data.symbol, data.address, operation_id
    ));

    println!(
        "Buying {:?} / {:?},
        address: {:?},
        operation_id: {:?}",
        token_info.token_symbol, token_info.token_name, token_info.token_address, operation_id,
    );

    if data.pool_aggregator()? == DexAgreggator::pumpfun {
        println!("💊 Token is in PUMPFUN");
        let signature = handle_pumpfun_buy(
            amount_in,
            route,
            rpc_clients,
            priority_fee,
            &keypair,
            new_buy,
            slippage,
            tip_fee,
            &token_info,
        )
        .await
        .expect("Error on PumpFun Handler");

        Ok(signature.to_string())
    } else if data.pool_aggregator()? == DexAgreggator::raydium {
        println!("⚡ Token is in RAYDIUM");
        let signature = handle_raydium_buy(
            amount_in,
            route,
            rpc_clients,
            priority_fee,
            &keypair,
            keypair_wsol_account,
            new_buy,
            slippage,
            tip_fee,
            &token_info,
        )
        .await
        .expect("Error on Raydium Handler");

        Ok(signature.to_string())
    } else if data.pool_aggregator()? == DexAgreggator::pumpswap {
        println!("💊 Token is in PUMPSWAP");
        let signature = handle_pumpswap_buy(
            amount_in,
            env_configuration,
            keypair,
            keypair_wsol_account,
            new_buy,
            operation_id,
            priority_fee,
            route,
            rpc_clients,
            slippage,
            tip_fee,
            &token_info,
        )
        .await
        .expect("Error on PumpSwap Handler");

        Ok(signature.to_string())
    } else {
        Err(anyhow::anyhow!("Not found a proper Dex to trade."))
    }
}

pub async fn sell(
    amount_in: f64,
    env_configuration: EnvConfiguration,
    route: Option<Route>,
    rpc_clients: Arc<RPCClients>,
    priority_fee: f64,
    keypair: &Keypair,
    keypair_wsol_account: Pubkey,
    operation_id: &String,
    slippage: f64,
    tip_fee: f64,
    token_in: &str,
) -> anyhow::Result<String> {
    let data = get_metadata_api(env_configuration, operation_id, token_in)
        .await
        .expect(&format!(
            "Error on Getting Metadata Api for {:?},
            operation_id: {:?}",
            token_in, operation_id
        ));

    let token_info = data.to_token_info().expect(&format!(
        "Error Transforming Api info to Token Info for {:?}/{:?}, 
            address: {:?}, 
            operation_id: {:?}",
        data.name, data.symbol, data.address, operation_id
    ));

    println!(
        "Buying {:?} / {:?},
        address: {:?},
        operation_id: {:?}",
        token_info.token_symbol, token_info.token_name, token_info.token_address, operation_id,
    );

    if data.pool_aggregator()? == DexAgreggator::pumpfun {
        println!("💊 Token is in PUMPFUN");
        let signature = handle_pumpfun_sell(
            amount_in,
            route,
            rpc_clients,
            priority_fee,
            &keypair,
            slippage,
            tip_fee,
            &token_info,
        )
        .await
        .expect("Error on PumpFun Handler");

        Ok(signature.to_string())
    } else if data.pool_aggregator()? == DexAgreggator::raydium {
        println!("⚡ Token is in RAYDIUM");
        let signature = handle_raydium_sell(
            amount_in,
            route,
            rpc_clients,
            priority_fee,
            &keypair,
            keypair_wsol_account,
            slippage,
            tip_fee,
            &token_info,
        )
        .await
        .expect("Error on Raydium Handler");

        Ok(signature.to_string())
    } else if data.pool_aggregator()? == DexAgreggator::pumpswap {
        println!("💊 Token is in PUMPSWAP");
        let signature = handle_pumpswap_sell(
            amount_in,
            keypair,
            keypair_wsol_account,
            priority_fee,
            route,
            rpc_clients,
            slippage,
            tip_fee,
            &token_info,
        )
        .await
        .expect("Error on PumpSwap Handler");

        Ok(signature.to_string())
    } else {
        Err(anyhow::anyhow!("Not found a proper Dex to trade"))
    }
}
