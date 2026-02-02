use borsh::{BorshDeserialize, BorshSerialize};

#[derive(BorshDeserialize, BorshSerialize, Clone, Debug)]
pub struct BuyLayoutPS {
    pub base_amount_out: u64,
    pub max_quote_amount_in: u64,
}

#[derive(BorshDeserialize, BorshSerialize, Clone, Debug)]
pub struct SellLayoutPS {
    pub base_amount_in: u64,
    pub min_quote_amount_out: u64,
}
