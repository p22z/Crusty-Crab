use borsh::BorshDeserialize;
use solana_sdk::pubkey::Pubkey;

/// Represents static configuration and metadata for an SPL token and its associated liquidity pool
#[derive(Clone, Debug, BorshDeserialize)]
pub struct TokenInfo {
    /// The mint address of the SPL token
    pub token_address: Pubkey,

    pub token_name: String,

    pub token_symbol: String,

    /// Number of decimal places for token precision (typically 6 or 9)
    pub token_decimals: u8,

    /// Total circulating supply of the token
    pub token_supply: f64,

    /// Address of the liquidity pool token mint
    pub amm: Option<Pubkey>,

    /// Vault holding the base token (coin) for the liquidity pool
    pub pool_coin: Option<Pubkey>,

    /// Vault holding the quote token (typically USDC/USDT) for the liquidity pool
    pub pool_pc: Option<Pubkey>,

    /// Whether in the order of the pools WSOL is on pc_wsol
    pub is_pc_wsol: Option<bool>,

    /// Bonding Curve PublicKey
    pub bc_pk: Option<Pubkey>,

    /// Bonding Curve Vault
    pub bc_pk_ata: Option<Pubkey>,

    /// PumpSwap Pool Address
    pub pool: Option<Pubkey>,

    /// PumpSwap Base Token Pool Acccount
    pub pool_base_token_account: Option<Pubkey>,

    /// PumpSwap Quote Token Pool Account
    pub pool_quote_token_account: Option<Pubkey>,
}
