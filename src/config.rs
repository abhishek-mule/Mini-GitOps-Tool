use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct AppConfig {
    pub app: String,
    pub env: String,
    pub compute: Compute,
    pub deploy: Deploy,
}

#[derive(Debug, Deserialize)]
pub struct Compute {
    pub replicas: u32,
    pub shape: String,
}

#[derive(Debug, Deserialize)]
pub struct Deploy {
    pub image: String,
    pub port: u16,
}
