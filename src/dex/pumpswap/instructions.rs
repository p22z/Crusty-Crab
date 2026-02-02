use borsh::to_vec;
use solana_sdk::{
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
    signature::Keypair,
    signer::Signer,
};

use crate::{
    config::constants::{
        ASSOCIATED_TOKEN_PROGRAM, DEFAULT_BUY, DEFAULT_SELL, GLOBALCONFIG, PROTOCOL_FEE_RECIPIENT,
        PROTOCOL_FEE_RECIPIENT_TOKEN_ACCOUNT, PUMPSWAPAMM, PUMPSWAP_EVENT_AUTHORITY,
        SYSTEM_PROGRAM, TOKEN_PROGRAM, WSOL,
    },
    dex::pumpswap::layouts::{BuyLayoutPS, SellLayoutPS},
    infra::layouts::TokenInfo,
};

pub fn get_pumpswap_swap_ix(
    amount_tokens: u64,
    amount_wsol: u64,
    is_buy: bool,
    keypair: &Keypair,
    keypair_token_account: Pubkey,
    keypair_wsol_account: Pubkey,
    token_info: &TokenInfo,
) -> anyhow::Result<Instruction> {
    let concatenated_data = match is_buy {
        true => {
            let buy_layout = BuyLayoutPS {
                base_amount_out: amount_tokens,
                max_quote_amount_in: amount_wsol,
            };

            let mut concatenated_data = Vec::from(DEFAULT_BUY);

            let serialized_data = to_vec(&buy_layout)?;

            concatenated_data.extend_from_slice(&serialized_data);

            concatenated_data
        }
        false => {
            let sell_layout = SellLayoutPS {
                base_amount_in: amount_tokens,
                min_quote_amount_out: amount_wsol,
            };

            let mut concatenated_data = Vec::from(DEFAULT_SELL);

            let serialized_data = to_vec(&sell_layout)?;

            concatenated_data.extend_from_slice(&serialized_data);

            concatenated_data
        }
    };

    let accounts = vec![
        AccountMeta::new_readonly(token_info.pool.unwrap(), false), // [writable] Pool
        AccountMeta::new(keypair.pubkey(), true), // [writable, signer, fee payer] User
        AccountMeta::new_readonly(GLOBALCONFIG, false), // [constant] Global config
        AccountMeta::new_readonly(token_info.token_address, false), // [writable] Base Mint
        AccountMeta::new_readonly(WSOL, false),   // [constant] Quote Mint
        AccountMeta::new(keypair_token_account, false), // [writable] User Base Token Account
        AccountMeta::new(keypair_wsol_account, false), // [writable] User Quote Token Account
        AccountMeta::new(token_info.pool_base_token_account.unwrap(), false), // [writable] Pool Base Token Account
        AccountMeta::new(token_info.pool_quote_token_account.unwrap(), false), // [writable] Pool Quote Token Account
        AccountMeta::new_readonly(PROTOCOL_FEE_RECIPIENT, false), // [constant] Protocol Fee Recipient
        AccountMeta::new(PROTOCOL_FEE_RECIPIENT_TOKEN_ACCOUNT, false), // [writable] Protocol Fee Recipient Token Account
        AccountMeta::new_readonly(TOKEN_PROGRAM, false), // [constant] Base Token Program
        AccountMeta::new_readonly(TOKEN_PROGRAM, false), // [constant] Quote Token Program
        AccountMeta::new_readonly(SYSTEM_PROGRAM, false), // [constant] System Program
        AccountMeta::new_readonly(ASSOCIATED_TOKEN_PROGRAM, false), // [constant] Associated Token Program
        AccountMeta::new_readonly(PUMPSWAP_EVENT_AUTHORITY, false), // [constant] Event Authority
        AccountMeta::new_readonly(PUMPSWAPAMM, false),              // [constant] Program
    ];

    let instruction = Instruction::new_with_bytes(PUMPSWAPAMM, &concatenated_data, accounts);

    Ok(instruction)
}
