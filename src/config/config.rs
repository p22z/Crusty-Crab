use std::env;

#[derive(Debug, Clone)]
pub struct EnvConfiguration {
    pub metadata_api_url: String,
    pub redis_url: String,
    pub swap_api_url: String,
}

pub fn get_env_configuration() -> EnvConfiguration {
    let redis_url = env::var("REDIS_URL").expect("REDIS_URL must be set");

    let metadata_api_url = env::var("METADATA_API_URL").expect("METADATA_API_URL must be set");

    let swap_api_url = env::var("SWAP_API_URL").expect("SWAP_API_URL must be set");

    let config = EnvConfiguration {
        metadata_api_url,
        redis_url,
        swap_api_url,
    };

    config
}
