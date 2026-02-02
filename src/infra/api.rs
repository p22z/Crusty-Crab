use std::str::FromStr;

use anyhow::{Ok, Result};
use reqwest::Client;
use serde::{Deserialize, Serialize};
use solana_sdk::pubkey::Pubkey;

use crate::{config::config::EnvConfiguration, infra::layouts::TokenInfo};

#[derive(Debug, Serialize, Deserialize)]
pub struct Post {
    pub address: String,
    pub decimals: u8,
    pub name: String,
    pub symbol: String,
    #[serde(rename = "totalSupply")]
    pub total_supply: f64,
    pub pumpfun: Option<PumpFunMetadata>,
    pub raydium: Option<RaydiumMetadata>,
    pub pumpswap: Option<PumpSwapMetadata>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PumpFunMetadata {
    pub mint: String,
    pub bonding_curve: String,
    pub associated_bonding_curve: String,
    pub metadata: String,
    pub user: String,
    pub timestamp: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RaydiumMetadata {
    pub amm: String,
    pub amm_open_orders: String,
    pub lp_mint: String,
    pub coin_mint: String,
    pub pc_mint: String,
    pub pool_coin_token_account: String,
    pub pool_pc_token_account: String,
    pub pool_withdraw_queue: String,
    pub amm_target_orders: String,
    pub pool_temp_lp: String,
    pub serum_market: String,
    pub user_wallet: String,
    pub user_token_coin: String,
    pub user_token_pc: String,
    pub user_lp_token_account: String,
    pub is_pc_wsol: bool,
    pub timestamp: u64,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct PumpSwapMetadata {
    pub pool: String,
    pub pool_base_token_account: String,
    pub pool_quote_token_account: String,
}

#[derive(PartialEq)]
pub enum DexAgreggator {
    pumpfun,
    raydium,
    pumpswap,
}

impl Post {
    pub fn pool_aggregator(&self) -> anyhow::Result<DexAgreggator> {
        match (&self.pumpfun, &self.raydium, &self.pumpswap) {
            (Some(_), None, None) => Ok(DexAgreggator::pumpfun),
            (Some(_), Some(_), None) => Ok(DexAgreggator::raydium),
            (Some(_), None, Some(_)) => Ok(DexAgreggator::pumpswap),
            (Some(_), Some(_), Some(_)) => Ok(DexAgreggator::pumpswap),
            (None, Some(_), None) => Ok(DexAgreggator::raydium),
            (None, Some(_), Some(_)) => Ok(DexAgreggator::pumpswap),
            (None, None, Some(_)) => Ok(DexAgreggator::pumpswap),
            (None, None, None) => Err(anyhow::anyhow!("Token is not on Pumpfun and Raydium")),
        }
    }

    pub fn to_token_info(&self) -> anyhow::Result<TokenInfo> {
        let (bc_pk, bc_pk_ata) = match &self.pumpfun {
            Some(pf) => (
                Some(Pubkey::from_str(&pf.bonding_curve)?),
                Some(Pubkey::from_str(&pf.associated_bonding_curve)?),
            ),
            None => (None, None),
        };

        let (amm, pool_coin, pool_pc, is_pc_wsol) = match &self.raydium {
            Some(r) => (
                Some(Pubkey::from_str(&r.amm)?),
                Some(Pubkey::from_str(&r.pool_coin_token_account)?),
                Some(Pubkey::from_str(&r.pool_pc_token_account)?),
                Some(r.is_pc_wsol),
            ),
            None => (None, None, None, None),
        };

        let (pool, pool_base_token_account, pool_quote_token_account) = match &self.pumpswap {
            Some(ps) => (
                Some(Pubkey::from_str(&ps.pool)?),
                Some(Pubkey::from_str(&ps.pool_base_token_account)?),
                Some(Pubkey::from_str(&ps.pool_quote_token_account)?),
            ),
            None => (None, None, None),
        };

        Ok(TokenInfo {
            token_address: Pubkey::from_str(&self.address)?,
            token_name: self.name.clone(),
            token_symbol: self.symbol.clone(),
            token_decimals: self.decimals,
            token_supply: self.total_supply,
            amm,
            pool_coin,
            pool_pc,
            is_pc_wsol,
            bc_pk,
            bc_pk_ata,
            pool,
            pool_base_token_account,
            pool_quote_token_account,
        })
    }
}

pub async fn get_metadata_api(
    env_configuration: EnvConfiguration,
    operation_id: &str,
    token_address: &str,
) -> Result<Post, anyhow::Error> {
    let client = Client::new();
    let response = client
        .get(format!(
            "{}/metadata/{}",
            env_configuration.metadata_api_url, token_address,
        ))
        .header("x-op-id", operation_id)
        .send()
        .await
        .expect("Error on Api Response");

    match response.status() {
        status if status.is_success() => {
            let posts: Post = response.json().await.map_err(|e| {
                println!("Failed to parse post: {:?}", e);
                e
            })?;
            Ok(posts) // Return first element
        }
        status => Err(anyhow::anyhow!(
            "Request failed with status code: {}",
            status
        )),
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct PriceResponse {
    token: String,
    price_in_wsol: f64,
    timestamp: u64,
}

pub async fn get_price_api(operation_id: &String, token_address: &str) -> anyhow::Result<f64> {
    let client = reqwest::Client::new();
    let price_api_url = std::env::var("PRICE_API_URL").expect("PRICE_API_URL is missing.");

    let response = client
        .get(format!("{}/price/{}", price_api_url, token_address))
        .header("x-op-id", operation_id)
        .send()
        .await?;

    // Check if the request was successful
    if response.status().is_success() {
        // Parse the JSON response
        let price_data: PriceResponse = response.json().await?;

        // Return just the price_in_wsol value
        Ok(price_data.price_in_wsol)
    } else {
        Err(anyhow::anyhow!("Request failed with status code"))
    }
}
