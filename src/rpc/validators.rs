use std::{str::FromStr, sync::Arc};

use rand::Rng;
use solana_client::{nonblocking::rpc_client::RpcClient, rpc_config::RpcSendTransactionConfig};
use solana_sdk::{
    commitment_config::{CommitmentConfig, CommitmentLevel},
    instruction::Instruction,
    message::{v0::Message, VersionedMessage},
    pubkey::Pubkey,
    signature::{Keypair, Signature},
    signer::Signer,
    system_instruction,
    transaction::VersionedTransaction,
};
use solana_transaction_status::UiTransactionEncoding;

use crate::{config::constants::SOL_DECIMALS, rpc::client::RPCClients};

pub async fn send_and_confirm_tx(
    client: &Arc<RpcClient>,
    instructions: Vec<Instruction>,
    keypair: &Keypair,
) -> anyhow::Result<Signature> {
    let recent_blockhash = client.get_latest_blockhash().await?;

    // Create Transaction Message
    let message = Message::try_compile(&keypair.pubkey(), &instructions, &vec![], recent_blockhash)
        .expect("Error while compiling Raydium tx Message");

    // Create Transaction
    let versioned_transaction =
        VersionedTransaction::try_new(VersionedMessage::V0(message), &[&keypair])
            .expect("Error while compiling Raydium VersionedTransaction");

    // Send Transaction Config
    let tx_config = RpcSendTransactionConfig {
        skip_preflight: false,
        preflight_commitment: Some(CommitmentLevel::Confirmed),
        encoding: Some(UiTransactionEncoding::Base64),
        max_retries: Some(5),
        min_context_slot: None,
    };

    // Send the transaction
    match client
        .send_and_confirm_transaction_with_spinner_and_config(
            &versioned_transaction,
            CommitmentConfig::confirmed(),
            tx_config,
        )
        .await
    {
        Ok(sig) => {
            println!("Tx signature: {:?}", sig);
            Ok(sig)
        }
        Err(e) => Err(anyhow::anyhow!("Error sending transaction: {:?}", e)),
    }
}

pub async fn jito_send_tx(
    rpc_clients: &Arc<RPCClients>,
    instructions: &mut Vec<Instruction>,
    keypair: &Keypair,
    tip_fee: f64,
) -> anyhow::Result<Signature> {
    let rpc_clients = Arc::clone(rpc_clients);

    // Add Jito Tip Instruction
    let tip_instruction = get_tip_instruction(keypair.pubkey(), tip_fee);
    instructions.push(tip_instruction);

    let recent_blockhash = rpc_clients.helius.get_latest_blockhash().await?;

    // Create Transaction Message
    let message = Message::try_compile(&keypair.pubkey(), &instructions, &vec![], recent_blockhash)
        .expect("Error while compiling Raydium tx Message");

    // Create Transaction
    let versioned_transaction =
        VersionedTransaction::try_new(VersionedMessage::V0(message), &[&keypair])
            .expect("Error while compiling Raydium VersionedTransaction");

    // Send both transactions concurrently and return the first successful response
    let result = tokio::select! {
        world_result = rpc_clients
        .jito_world
        .send_transaction(
            &versioned_transaction,
        ) => {
            world_result.map(|sig| {
                println!("Jito World Tx signature: {:?}", sig);
                sig
            })
        },
        amsterdam_result = rpc_clients
            .jito_amsterdam
            .send_transaction(
                &versioned_transaction,
            ) => {
                amsterdam_result.map(|sig| {
                    println!("Amsterdam Tx signature: {:?}", sig);
                    sig
                })
            },
        frankfurt_result = rpc_clients
            .jito_frankfurt
            .send_transaction(
                &versioned_transaction,
            )  => {
                frankfurt_result.map(|sig| {
                    println!("Frankfurt Tx signature: {:?}", sig);
                    sig
                })
            },
        newyork_result = rpc_clients
            .jito_newyork
            .send_transaction(
                &versioned_transaction,
            )  => {
                newyork_result.map(|sig| {
                    println!("New York Tx signature: {:?}", sig);
                    sig
                })
            },
        tokio_result = rpc_clients
            .jito_tokyo
            .send_transaction(
                &versioned_transaction,
            )  => {
                tokio_result.map(|sig| {
                    println!("Tokio Tx signature: {:?}", sig);
                    sig
                })
            },
        salt_lake_result = rpc_clients
            .jito_saltlake
            .send_transaction(
                &versioned_transaction,
            )  => {
                salt_lake_result.map(|sig| {
                    println!("Salt Lake Tx signature: {:?}", sig);
                    sig
                })
            },
    };

    // Handle the result
    match result {
        Ok(sig) => Ok(sig),
        Err(e) => Err(anyhow::anyhow!("Error sending transaction: {:?}", e)),
    }
}

pub const TIP_ADDRESSES: [&str; 8] = [
    "96gYZGLnJYVFmbjzopPSU6QiEV5fGqZNyN9nmNhvrZU5",
    "HFqU5x63VTqvQss8hp11i4wVV8bD44PvwucfZ2bU7gRe",
    "Cw8CFyM9FkoMi7K7Crf6HNQqf4uEMzpKw6QNghXLvLkY",
    "ADaUMid9yfUytqMBgopwjb2DTLSokTSzL1zt6iGPaS49",
    "DfXygSm4jCyNCybVYYK6DwvWqjKee8pbDmJGcLWNDXjh",
    "ADuUkR4vqLUMWXxW9gh6D6L8pMSawimctcNZ5pGwDcEt",
    "DttWaMuVvTiduZRnguLF7jNxTgiMBZ1hyAumKUiL2KRL",
    "3AVi9Tg9Uo68tJfuvoKvqKNWKkC5wPdSSdeBnizKZ6jT",
];

pub fn get_tip_instruction(pubkey: Pubkey, tip_amount: f64) -> Instruction {
    let mut rng = rand::thread_rng();
    let tip_address = Pubkey::from_str(TIP_ADDRESSES[rng.gen_range(0..TIP_ADDRESSES.len())])
        .expect("Failed to parse tip address pubkey");
    let tip_amount_lamported = (tip_amount * 10_f64.powf(SOL_DECIMALS as f64)) as u64;

    system_instruction::transfer(&pubkey, &tip_address, tip_amount_lamported)
}
