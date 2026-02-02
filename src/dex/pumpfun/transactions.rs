use solana_sdk::{
    compute_budget::ComputeBudgetInstruction, instruction::Instruction, signature::Keypair,
    signer::Signer,
};
use spl_associated_token_account::{
    get_associated_token_address, instruction::create_associated_token_account,
};

use crate::{
    config::constants::TOKEN_PROGRAM,
    dex::pumpfun::instructions::{
        get_pumpfun_buy_swap_instruction, get_pumpfun_sell_swap_instruction,
    },
    infra::layouts::TokenInfo,
    rpc::fees::get_compute_unit_price,
};

pub fn buy_pumpfun_tx(
    amount_in: u64,
    amount_out: u64,
    priority_fee: f64,
    keypair: &Keypair,
    new_buy: bool,
    token_info: &TokenInfo,
) -> anyhow::Result<Vec<Instruction>> {
    // Adding a 1% Pumpfun Fee
    let amount_in_with_fees = amount_in + (amount_in / 100);

    // Compute Unit Limit
    let cul = ComputeBudgetInstruction::set_compute_unit_limit(50_000);
    let nb_cul = ComputeBudgetInstruction::set_compute_unit_limit(80_000);

    // Compute Unit Price
    let compute_unit_price = get_compute_unit_price(50_000, priority_fee);
    let nb_compute_unit_price = get_compute_unit_price(70_000, priority_fee);
    let cup = ComputeBudgetInstruction::set_compute_unit_price(compute_unit_price);
    let nb_cup = ComputeBudgetInstruction::set_compute_unit_price(nb_compute_unit_price);

    // Set Loaded Account Data Size Limit
    let ladsl = ComputeBudgetInstruction::set_loaded_accounts_data_size_limit(180_000);
    let nb_ladsl = ComputeBudgetInstruction::set_loaded_accounts_data_size_limit(400_000);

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
    let pbsi = get_pumpfun_buy_swap_instruction(
        amount_in_with_fees,
        amount_out,
        keypair.pubkey(),
        gata,
        token_info,
    )?;

    // Create Transaction Instructions
    let instructions = if new_buy {
        vec![nb_cul, nb_cup, nb_ladsl, cata, pbsi]
    } else {
        vec![cul, cup, ladsl, pbsi]
    };

    Ok(instructions)
}

pub fn sell_pumpfun_tx(
    amount_in: u64,
    amount_out: u64,
    priority_fee: f64,
    keypair: &Keypair,
    token_info: &TokenInfo,
) -> anyhow::Result<Vec<Instruction>> {
    // Adding a 1% Pumpfun Fee
    let amount_out_with_fees = (amount_out - (amount_out / 100)) as u64;

    // Compute Unit Limit
    let cul = ComputeBudgetInstruction::set_compute_unit_limit(46_000);

    // Compute Unit Price
    let compute_unit_price = get_compute_unit_price(46_000, priority_fee);
    let cup = ComputeBudgetInstruction::set_compute_unit_price(compute_unit_price);

    // Set Loaded Account Data Size Limit
    let ladsl = ComputeBudgetInstruction::set_loaded_accounts_data_size_limit(300_000);

    // Get Associated Token Account
    let gata = get_associated_token_address(&keypair.pubkey(), &token_info.token_address);

    // Raydium Buy Swap Instructions
    let pbsi = get_pumpfun_sell_swap_instruction(
        amount_in,
        amount_out_with_fees,
        keypair.pubkey(),
        gata,
        token_info,
    )?;

    // Create Transaction Instructions
    let instructions = vec![cul, cup, pbsi, ladsl];

    Ok(instructions)
}
