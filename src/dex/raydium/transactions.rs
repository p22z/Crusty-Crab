use std::vec;

use solana_sdk::{
    compute_budget::ComputeBudgetInstruction, instruction::Instruction, pubkey::Pubkey,
    signature::Keypair, signer::Signer,
};
use spl_associated_token_account::instruction::create_associated_token_account;

use crate::{
    config::constants::TOKEN_PROGRAM, dex::raydium::instructions::create_raydium_swap_instruction,
    infra::layouts::TokenInfo, rpc::fees::get_compute_unit_price,
};

pub fn buy_raydium_tx(
    amount_in: u64,
    amount_out: u64,
    priority_fee: f64,
    keypair: &Keypair,
    keypair_wsol_account: Pubkey,
    new_buy: bool,
    token_info: &TokenInfo,
) -> anyhow::Result<Vec<Instruction>> {
    // Compute Unit Limit
    let cul = ComputeBudgetInstruction::set_compute_unit_limit(40_000);
    let nb_cul = ComputeBudgetInstruction::set_compute_unit_limit(60_000);

    // Compute Unit Price
    let compute_unit_price = get_compute_unit_price(40_000, priority_fee);
    let nb_compute_unit_price = get_compute_unit_price(60_000, priority_fee);
    let cup = ComputeBudgetInstruction::set_compute_unit_price(compute_unit_price);
    let nb_cup = ComputeBudgetInstruction::set_compute_unit_price(nb_compute_unit_price);

    // Set Loaded Account Data Size Limit
    let ladsl = ComputeBudgetInstruction::set_loaded_accounts_data_size_limit(140_000);
    let nb_ladsl = ComputeBudgetInstruction::set_loaded_accounts_data_size_limit(400_000);

    // Create Associated Token Account for SPL Token
    let cata = create_associated_token_account(
        &keypair.pubkey(),         // funding_address
        &keypair.pubkey(),         // keypair_address
        &token_info.token_address, // token_mint_address
        &TOKEN_PROGRAM,            // token_program
    );

    // Raydium Buy Swap Instructions
    let rbsi = create_raydium_swap_instruction(
        amount_in,
        true,
        amount_out,
        keypair.pubkey(),
        keypair_wsol_account,
        token_info,
    );

    // Create Transaction Instructions
    let instructions = if new_buy {
        vec![nb_cul, nb_cup, cata, rbsi, nb_ladsl]
    } else {
        vec![cul, cup, rbsi, ladsl]
    };

    Ok(instructions)
}

pub fn sell_raydium_tx(
    amount_in: u64,
    amount_out: u64,
    priority_fee: f64,
    keypair: &Keypair,
    keypair_wsol_account: &Pubkey,
    token_info: &TokenInfo,
) -> anyhow::Result<Vec<Instruction>> {
    // Compute Unit Limit
    let cul = ComputeBudgetInstruction::set_compute_unit_limit(40_000);

    // Compute Unit Price
    let compute_unit_price = get_compute_unit_price(40_000, priority_fee);
    let cup = ComputeBudgetInstruction::set_compute_unit_price(compute_unit_price);

    // Set Loaded Account Data Size Limit
    let ladsl = ComputeBudgetInstruction::set_loaded_accounts_data_size_limit(150_000);

    // Raydium Buy Swap Instructions
    let rbsi = create_raydium_swap_instruction(
        amount_in,
        false,
        amount_out,
        keypair.pubkey(),
        *keypair_wsol_account,
        token_info,
    );

    // Create Transaction Instructions
    let instructions = vec![cul, cup, rbsi, ladsl];

    Ok(instructions)
}
