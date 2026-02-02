use solana_sdk::{
    compute_budget::ComputeBudgetInstruction, instruction::Instruction, pubkey::Pubkey,
    signature::Keypair, signer::Signer,
};
use spl_associated_token_account::{
    get_associated_token_address, instruction::create_associated_token_account,
};

use crate::{
    config::constants::TOKEN_PROGRAM, dex::pumpswap::instructions::get_pumpswap_swap_ix,
    infra::layouts::TokenInfo, rpc::fees::get_compute_unit_price,
};

pub fn buy_pumpswap_tx(
    amount_in: u64,
    amount_out: u64,
    keypair: &Keypair,
    keypair_wsol_account: Pubkey,
    new_buy: bool,
    priority_fee: f64,
    token_info: &TokenInfo,
) -> anyhow::Result<Vec<Instruction>> {
    // Adding a 1% Pumpfun Fee
    let amount_in_with_fees = amount_in + (amount_in / 100);

    // Compute Unit Limit
    let cul = ComputeBudgetInstruction::set_compute_unit_limit(100_000);
    let nb_cul = ComputeBudgetInstruction::set_compute_unit_limit(200_000);

    // Compute Unit Price
    let compute_unit_price = get_compute_unit_price(100_000, priority_fee);
    let nb_compute_unit_price = get_compute_unit_price(200_000, priority_fee);
    let cup = ComputeBudgetInstruction::set_compute_unit_price(compute_unit_price);
    let nb_cup = ComputeBudgetInstruction::set_compute_unit_price(nb_compute_unit_price);

    // Set Loaded Account Data Size Limit
    // let ladsl = ComputeBudgetInstruction::set_loaded_accounts_data_size_limit(0_000);
    // let nb_ladsl = ComputeBudgetInstruction::set_loaded_accounts_data_size_limit(400_000);

    // Create Associated Token Account for SPL Token
    let cata = create_associated_token_account(
        &keypair.pubkey(),
        &keypair.pubkey(),
        &token_info.token_address,
        &TOKEN_PROGRAM,
    );

    // Get Associated Token Account
    let gata = get_associated_token_address(&keypair.pubkey(), &token_info.token_address);

    // Pumpfun Buy Swap Instructions
    let pbsi = get_pumpswap_swap_ix(
        amount_out,
        amount_in_with_fees,
        true,
        keypair,
        gata,
        keypair_wsol_account,
        token_info,
    )?;

    // Create Transaction Instructions
    let instructions = if new_buy {
        vec![nb_cul, nb_cup, cata, pbsi]
    } else {
        vec![cul, cup, pbsi]
    };

    Ok(instructions)
}

pub fn sell_pumpswap_tx(
    amount_in: u64,
    amount_out: u64,
    keypair: &Keypair,
    keypair_wsol_account: Pubkey,
    priority_fee: f64,
    token_info: &TokenInfo,
) -> anyhow::Result<Vec<Instruction>> {
    // Adding a 1% Pumpfun Fee
    let amount_out_with_fees = amount_out + (amount_out / 100);

    // Compute Unit Limit
    let cul = ComputeBudgetInstruction::set_compute_unit_limit(100_000);

    // Compute Unit Price
    let compute_unit_price = get_compute_unit_price(100_000, priority_fee);
    let cup = ComputeBudgetInstruction::set_compute_unit_price(compute_unit_price);

    // Set Loaded Account Data Size Limit
    // let ladsl = ComputeBudgetInstruction::set_loaded_accounts_data_size_limit(0_000);

    // Get Associated Token Account
    let gata = get_associated_token_address(&keypair.pubkey(), &token_info.token_address);

    // Pumpfun Buy Swap Instructions
    let pbsi = get_pumpswap_swap_ix(
        amount_in,
        amount_out_with_fees,
        false,
        keypair,
        gata,
        keypair_wsol_account,
        token_info,
    )?;

    // Create Transaction Instructions
    let instructions = vec![cul, cup, pbsi];

    Ok(instructions)
}
