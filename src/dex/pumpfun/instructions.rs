use borsh::to_vec;
use solana_sdk::{
    instruction::{AccountMeta, Instruction},
    pubkey::Pubkey,
};

use crate::{
    config::constants::{
        ASSOCIATED_TOKEN_PROGRAM, DEFAULT_BUY, DEFAULT_SELL, PUMPFUN_EVENT_AUTHORITY,
        PUMPFUN_FEE_RECIPENT, PUMPFUN_GLOBAL, PUMPFUN_PROGRAM, RENT_PROGRAM, SYSTEM_PROGRAM,
        TOKEN_PROGRAM,
    },
    dex::pumpfun::layouts::{BuyLayoutPF, SellLayoutPF},
    infra::layouts::TokenInfo,
};

pub fn get_pumpfun_buy_swap_instruction(
    max_amount_in: u64,
    amount_out: u64,
    keypair_pubkey: Pubkey,
    keypair_token_account: Pubkey,
    token_info: &TokenInfo,
) -> anyhow::Result<Instruction> {
    let buy_layout = BuyLayoutPF {
        amount: amount_out,          // 6 decimals
        max_sol_cost: max_amount_in, // 9 decimals
    };

    let mut concatenated_data = Vec::from(DEFAULT_BUY);

    let serialized_data = to_vec(&buy_layout)?;

    concatenated_data.extend_from_slice(&serialized_data);

    let accounts = vec![
        AccountMeta::new_readonly(PUMPFUN_GLOBAL, false),
        AccountMeta::new(PUMPFUN_FEE_RECIPENT, false),
        AccountMeta::new_readonly(token_info.token_address, false),
        AccountMeta::new(
            token_info
                .bc_pk
                .expect("Tried to generate PF buy instruction but bc_pk is missing"),
            false,
        ),
        AccountMeta::new(
            token_info
                .bc_pk_ata
                .expect("Tried to generate PF buy instruction but bc_pk_ata is missing"),
            false,
        ),
        AccountMeta::new(keypair_token_account, false),
        AccountMeta::new(keypair_pubkey, true),
        AccountMeta::new_readonly(SYSTEM_PROGRAM, false),
        AccountMeta::new_readonly(TOKEN_PROGRAM, false),
        AccountMeta::new_readonly(RENT_PROGRAM, false),
        AccountMeta::new_readonly(PUMPFUN_EVENT_AUTHORITY, false),
        AccountMeta::new_readonly(PUMPFUN_PROGRAM, false),
    ];

    let instruction = Instruction::new_with_bytes(PUMPFUN_PROGRAM, &concatenated_data, accounts);

    Ok(instruction)
}

pub fn get_pumpfun_sell_swap_instruction(
    amount_in: u64,
    min_amount_out: u64,
    keypair_pubkey: Pubkey,
    keypair_token_account: Pubkey,
    token_info: &TokenInfo,
) -> anyhow::Result<Instruction> {
    let sell_layout = SellLayoutPF {
        amount: amount_in,              // 6 decimals
        min_sol_output: min_amount_out, // 9 decimals
    };

    let mut concatenated_data = Vec::from(DEFAULT_SELL);

    let serialized_data = to_vec(&sell_layout)?;

    concatenated_data.extend_from_slice(&serialized_data);

    let accounts = vec![
        AccountMeta::new_readonly(PUMPFUN_GLOBAL, false),
        AccountMeta::new(PUMPFUN_FEE_RECIPENT, false),
        AccountMeta::new_readonly(token_info.token_address, false),
        AccountMeta::new(
            token_info
                .bc_pk
                .expect("Tried to generate PF sell instruction but bc_pk is missing"),
            false,
        ),
        AccountMeta::new(
            token_info
                .bc_pk_ata
                .expect("Tried to generate PF sell instruction but bc_pk_ata is missing"),
            false,
        ),
        AccountMeta::new(keypair_token_account, false),
        AccountMeta::new(keypair_pubkey, true),
        AccountMeta::new_readonly(SYSTEM_PROGRAM, false),
        AccountMeta::new_readonly(ASSOCIATED_TOKEN_PROGRAM, false),
        AccountMeta::new_readonly(TOKEN_PROGRAM, false),
        AccountMeta::new_readonly(PUMPFUN_EVENT_AUTHORITY, false),
        AccountMeta::new_readonly(PUMPFUN_PROGRAM, false),
    ];

    let instruction = Instruction::new_with_bytes(PUMPFUN_PROGRAM, &concatenated_data, accounts);

    Ok(instruction)
}
