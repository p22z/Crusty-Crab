use std::{
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use anyhow::Result;
use fred::{
    prelude::{ClientLike, Config, EventInterface, PubsubInterface, TcpConfig},
    types::Builder,
};
use serde::{Deserialize, Serialize};
use solana_sdk::signer::Signer;

use crate::{
    config::config::EnvConfiguration,
    infra::{
        actions::{buy, sell},
        strategies::get_strategy_config,
    },
    rpc::client::RPCClients,
};

#[derive(Debug, Serialize, Deserialize)]
struct TradeOrder {
    #[serde(rename = "amountIn")]
    amount_in: f64,
    #[serde(rename = "isFirstTrade")]
    is_first_trade: bool,
    #[serde(rename = "fee")]
    priority_fee: f64,
    route: Option<Route>,
    #[serde(rename = "routeFee")]
    route_fee: Option<f64>,
    #[serde(rename = "operationId")]
    operation_id: String,
    slippage: f64,
    #[serde(rename = "strategyKey")]
    strategy_key: String,
    tag: String,
    #[serde(rename = "tokenIn")]
    token_in: String,
    #[serde(rename = "tokenOut")]
    token_out: String,
}

#[derive(Debug, Serialize, Deserialize)]
struct TradeOrderExecuted {
    #[serde(rename = "amountIn")]
    amount_in: f64,
    #[serde(rename = "amountOut")]
    amount_out: f64,
    #[serde(rename = "operationId")]
    operation_id: String,
    #[serde(rename = "strategyKey")]
    strategy_key: String,
    signature: String,
    tag: String,
    timestamp: u128,
    #[serde(rename = "tokenIn")]
    token_in: String,
    #[serde(rename = "tokenOut")]
    token_out: String,
    #[serde(rename = "walletAddress")]
    wallet_address: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub enum Route {
    None,
    #[allow(non_camel_case_types)]
    jito,
}

pub async fn subscribe_to_trades(
    rpc_clients: Arc<RPCClients>,
    env_configuration: EnvConfiguration,
) -> Result<()> {
    let config = Config::from_url(&env_configuration.redis_url)?;

    let publisher_client = Builder::from_config(config)
        .with_connection_config(|config| {
            config.connection_timeout = Duration::from_secs(5);
            config.tcp = TcpConfig {
                nodelay: Some(true),
                ..Default::default()
            };
        })
        .with_performance_config(|config| {
            config.broadcast_channel_capacity = 64;
        })
        .build()?;

    let subscriber_client = publisher_client.clone_new();

    publisher_client.init().await?;
    subscriber_client.init().await?;

    let publisher_client = Arc::new(publisher_client);

    println!("Connected to Infra - Waiting for Messages");

    subscriber_client
        .subscribe("sol-trading-place-order")
        .await?;

    let (_tx, rx) = tokio::sync::oneshot::channel::<()>();

    let _message_handle = subscriber_client
        .on_message(move |message| {
            let rpc_clients = Arc::clone(&rpc_clients);
            let publisher_client = Arc::clone(&publisher_client);

            {
                let value = env_configuration.clone();
                async move {
                    tokio::spawn(async move {
                        if message.channel != "sol-trading-place-order" {
                            return;
                        }

                        let message_content = match message.value.as_string() {
                            Some(content) => content,
                            None => {
                                println!("Redis Message Handle - Invalid message format");
                                return;
                            }
                        };

                        let trade_order_result =
                            match serde_json::from_str::<TradeOrder>(&message_content) {
                                Ok(order) => order,
                                Err(e) => {
                                    println!("Error parsing Trade Order JSON: {:?}", e);
                                    println!(
                                        "Error parsing Trade Order JSON: {:?}",
                                        message_content
                                    );
                                    return;
                                }
                            };

                        println!("Received trade order: {:?}", trade_order_result);

                        if trade_order_result.amount_in == 0.0 {
                            println!(
                                "Amount In = {:?}, Trade is avoided because amount_in = 0.0",
                                trade_order_result.amount_in
                            );
                            return;
                        }

                        let (keypair, keypair_wsol_account) =
                            get_strategy_config(&trade_order_result.strategy_key).expect(&format!(
                                "Strategy Key {:?} not Found",
                                trade_order_result.strategy_key
                            ));

                        let signature = if trade_order_result.token_in
                            == "So11111111111111111111111111111111111111112"
                        {
                            let signature = buy(
                                trade_order_result.amount_in,
                                value.clone(),
                                &keypair,
                                keypair_wsol_account,
                                trade_order_result.is_first_trade,
                                &trade_order_result.operation_id,
                                trade_order_result.priority_fee,
                                trade_order_result.route,
                                rpc_clients,
                                trade_order_result.slippage / 100.0,
                                trade_order_result.route_fee.unwrap_or(0.0),
                                &trade_order_result.token_out,
                            )
                            .await
                            .expect("Error executing buy");

                            signature
                        } else if trade_order_result.token_out
                            == "So11111111111111111111111111111111111111112"
                        {
                            let signature = sell(
                                trade_order_result.amount_in,
                                env_configuration.clone(),
                                trade_order_result.route,
                                rpc_clients,
                                trade_order_result.priority_fee,
                                &keypair,
                                keypair_wsol_account,
                                &trade_order_result.operation_id,
                                trade_order_result.slippage / 100.0,
                                trade_order_result.route_fee.unwrap_or(0.0),
                                &trade_order_result.token_in,
                            )
                            .await
                            .expect("Error executing sell");

                            signature
                        } else {
                            println!("SOL token not found in token_in/token_out");
                            return;
                        };

                        let order_executed = TradeOrderExecuted {
                            amount_in: trade_order_result.amount_in,
                            amount_out: 0.0_f64,
                            token_in: trade_order_result.token_in,
                            token_out: trade_order_result.token_out,
                            signature,
                            operation_id: trade_order_result.operation_id,
                            strategy_key: trade_order_result.strategy_key,
                            timestamp: SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .expect("Time went backwards")
                                .as_millis(),
                            wallet_address: keypair.pubkey().to_string(),
                            tag: trade_order_result.tag,
                        };

                        println!("Trade Order Executed - {:?}", order_executed);

                        if let Err(e) = publisher_client
                            .publish::<String, &str, String>(
                                "sol-trading-executed",
                                serde_json::to_string(&order_executed).unwrap_or_default(),
                            )
                            .await
                        {
                            println!("Error sending trade order excuted through redis: {:?}", e);
                        }
                    });
                    Ok(())
                }
            }
        })
        .await
        .map_err(|e| {
            println!("Failed to set message handler: {:?}", e);
            anyhow::anyhow!("Failed to set message handler: {:?}", e)
        })?;

    rx.await.ok();

    Ok(())
}
