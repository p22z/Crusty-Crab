use borsh::{BorshDeserialize, BorshSerialize};

#[derive(BorshSerialize, BorshDeserialize, Clone, Debug)]
pub struct BondingCurveLayoutPF {
    pub virtual_token_reserves: u64,
    pub virtual_sol_reserves: u64,
    real_token_reserves: u64,
    real_sol_reserves: u64,
    token_total_supply: u64,
    complete: bool,
}

#[derive(BorshSerialize, BorshDeserialize, Clone, Debug)]
pub struct BuyLayoutPF {
    pub amount: u64,
    pub max_sol_cost: u64,
}

#[derive(BorshSerialize, BorshDeserialize, Clone, Debug)]
pub struct SellLayoutPF {
    pub amount: u64,
    pub min_sol_output: u64,
}
