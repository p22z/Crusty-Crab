use std::{env, str::FromStr};

use anyhow::Result;
use solana_sdk::{pubkey::Pubkey, signature::Keypair};

pub fn get_strategy_config(strategy_id: &str) -> Result<(Keypair, Pubkey)> {
    match strategy_id {
        "hvt" => {
            let private_key = env::var("HVT_PRIVATE_KEY").expect("HVT_PRIVATE_KEY must be set");
            let keypair = Keypair::from_base58_string(&private_key);
            let keypair_wsol_account =
                Pubkey::from_str("J147hsgi1FgPuMJhb3xjusA25RehidAsekGqDJHXVhCv")
                    .expect("WSOL_ACCOUNT must be set");

            Ok((keypair, keypair_wsol_account))
        }
        "algobot1" => {
            let private_key =
                env::var("ALGOBOT1_PRIVATE_KEY").expect("ALGOBOT1_PRIVATE_KEY must be set");
            let keypair = Keypair::from_base58_string(&private_key);
            let keypair_wsol_account =
                Pubkey::from_str("9kkKuyhbWiUhcam35gZgMpzdTUz9NQsp2HC6nqWVkeB3")
                    .expect("WSOL_ACCOUNT must be set");

            Ok((keypair, keypair_wsol_account))
        }
        "algobot2" => {
            let private_key =
                env::var("ALGOBOT2_PRIVATE_KEY").expect("ALGOBOT2_PRIVATE_KEY must be set");
            let keypair = Keypair::from_base58_string(&private_key);
            let keypair_wsol_account =
                Pubkey::from_str("5pznDpHFsck7ZwFxvAdtRFxJFRdi7ZmPcQR2nTbdVXmW")
                    .expect("WSOL_ACCOUNT must be set");

            Ok((keypair, keypair_wsol_account))
        }
        "algobot3" => {
            let private_key =
                env::var("ALGOBOT3_PRIVATE_KEY").expect("ALGOBOT3_PRIVATE_KEY must be set");
            let keypair = Keypair::from_base58_string(&private_key);
            let keypair_wsol_account =
                Pubkey::from_str("6SFkqCxpASUYAjYrqtyYnML3oeJMFCztYTenbzLQw3yE")
                    .expect("WSOL_ACCOUNT must be set");

            Ok((keypair, keypair_wsol_account))
        }
        "algobot4" => {
            let private_key =
                env::var("ALGOBOT4_PRIVATE_KEY").expect("ALGOBOT4_PRIVATE_KEY must be set");
            let keypair = Keypair::from_base58_string(&private_key);
            let keypair_wsol_account =
                Pubkey::from_str("Afk57gX7zBBGBpU6FKqkRi8jtbDXy8pmVsjDJB8g7Car")
                    .expect("WSOL_ACCOUNT must be set");

            Ok((keypair, keypair_wsol_account))
        }
        "anti-farm" => {
            let private_key =
                env::var("ANTIFARM_PRIVATE_KEY").expect("ANTIFARM_PRIVATE_KEY must be set");
            let keypair = Keypair::from_base58_string(&private_key);
            let keypair_wsol_account =
                Pubkey::from_str("J4LGcwGH64SAkx4TtC3Xn2pVdvGfgqBWRhFYaE4fUr6Y")
                    .expect("WSOL_ACCOUNT must be set");

            Ok((keypair, keypair_wsol_account))
        }
        "insiders" => {
            let private_key =
                env::var("INSIDERS_PRIVATE_KEY").expect("INSIDERS_PRIVATE_KEY must be set");
            let keypair = Keypair::from_base58_string(&private_key);
            let keypair_wsol_account =
                Pubkey::from_str("GxYNUdPLKkuwJJG648LUtBTz6wn5vc1A4mUAsPgLc9qv")
                    .expect("WSOL_ACCOUNT must be set");

            Ok((keypair, keypair_wsol_account))
        }
        "news" => {
            let private_key = env::var("NEWS_PRIVATE_KEY").expect("NEWS_PRIVATE_KEY must be set");
            let keypair = Keypair::from_base58_string(&private_key);
            let keypair_wsol_account =
                Pubkey::from_str("75VUgJ6Zp8e3MUtf9Kwypfyh9bCxyR7mmC8YPF2c9D66")
                    .expect("WSOL_ACCOUNT must be set");

            Ok((keypair, keypair_wsol_account))
        }
        "telegram" => {
            let private_key =
                env::var("TELEGRAM_PRIVATE_KEY").expect("TELEGRAM_PRIVATE_KEY must be set");
            let keypair = Keypair::from_base58_string(&private_key);
            let keypair_wsol_account =
                Pubkey::from_str("7YPKnHN7xHwKKS8ncGSTX8uPvrHmJ1NWvXfQDjp3UxnS")
                    .expect("WSOL_ACCOUNT must be set");

            Ok((keypair, keypair_wsol_account))
        }
        "twitter" => {
            let private_key =
                env::var("TWITTER_PRIVATE_KEY").expect("TWITTER_PRIVATE_KEY must be set");
            let keypair = Keypair::from_base58_string(&private_key);
            let keypair_wsol_account =
                Pubkey::from_str("7YPKnHN7xHwKKS8ncGSTX8uPvrHmJ1NWvXfQDjp3UxnS")
                    .expect("WSOL_ACCOUNT must be set");

            Ok((keypair, keypair_wsol_account))
        }
        "unic" => {
            let private_key = env::var("UNIC_PRIVATE_KEY").expect("UNIC_PRIVATE_KEY must be set");
            let keypair = Keypair::from_base58_string(&private_key);
            let keypair_wsol_account =
                Pubkey::from_str("3HGwD5ejgNn2AHCLd7HbmKVaumrpGeQCzBMmByHH1cEg")
                    .expect("WSOL_ACCOUNT must be set");

            Ok((keypair, keypair_wsol_account))
        }
        "test" => {
            let private_key = env::var("TEST_PRIVATE_KEY").expect("TEST_PRIVATE_KEY must be set");
            let keypair = Keypair::from_base58_string(&private_key);
            let keypair_wsol_account =
                Pubkey::from_str("3YiQuHbLMA4wiN3nKLKoQXi9JiGM5pz343yqokkWTCWV")
                    .expect("WSOL_ACCOUNT must be set");

            Ok((keypair, keypair_wsol_account))
        }
        _ => {
            panic!("No strategy ID Found")
        }
    }
}
