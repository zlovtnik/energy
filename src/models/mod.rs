use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SSHConnection {
    pub id: Uuid,
    pub name: String,
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: Option<String>,
    pub private_key_path: Option<String>,
    pub market_niche: MarketNiche,
    pub created_at: chrono::DateTime<chrono::Utc>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum MarketNiche {
    Retail,
    Wholesale,
    Inventory,
    Analytics,
    Logistics,
    Custom,
}

impl std::fmt::Display for MarketNiche {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Retail => write!(f, "Retail"),
            Self::Wholesale => write!(f, "Wholesale"),
            Self::Inventory => write!(f, "Inventory"),
            Self::Analytics => write!(f, "Analytics"),
            Self::Logistics => write!(f, "Logistics"),
            Self::Custom => write!(f, "Custom"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShoppingCart {
    pub id: Uuid,
    pub market_niche: MarketNiche,
    pub items: Vec<CartItem>,
    pub total: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CartItem {
    pub product_id: String,
    pub name: String,
    pub quantity: u32,
    pub price: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub connections: Vec<SSHConnection>,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            connections: Vec::new(),
        }
    }
}
