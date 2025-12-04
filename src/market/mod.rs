use crate::models::{MarketNiche, ShoppingCart, CartItem};
use serde_json::json;
use uuid::Uuid;

pub struct MarketManager {
    active_niche: MarketNiche,
}

impl MarketManager {
    #[allow(dead_code)]
    pub fn new(niche: MarketNiche) -> Self {
        Self {
            active_niche: niche,
        }
    }

    #[allow(dead_code)]
    pub fn create_cart(&self) -> ShoppingCart {
        ShoppingCart {
            id: Uuid::new_v4(),
            market_niche: self.active_niche,
            items: Vec::new(),
            total: 0.0,
        }
    }

    #[allow(dead_code)]
    pub fn add_item_to_cart(
        &self,
        cart: &mut ShoppingCart,
        product_id: String,
        name: String,
        quantity: u32,
        price: f64,
    ) {
        let item = CartItem {
            product_id,
            name,
            quantity,
            price,
        };

        cart.items.push(item);
        self.recalculate_total(cart);
    }

    #[allow(dead_code)]
    pub fn remove_item_from_cart(&self, cart: &mut ShoppingCart, product_id: &str) {
        cart.items.retain(|item| item.product_id != product_id);
        self.recalculate_total(cart);
    }

    fn recalculate_total(&self, cart: &mut ShoppingCart) {
        cart.total = cart
            .items
            .iter()
            .map(|item| item.price * item.quantity as f64)
            .sum();
    }

    #[allow(dead_code)]
    pub fn get_niche_config(&self) -> serde_json::Value {
        match self.active_niche {
            crate::models::MarketNiche::Retail => {
                json!({
                    "niche": "Retail",
                    "features": ["inventory_tracking", "point_of_sale", "customer_management"],
                    "tax_rate": 0.08
                })
            }
            crate::models::MarketNiche::Wholesale => {
                json!({
                    "niche": "Wholesale",
                    "features": ["bulk_ordering", "inventory_management", "supplier_management"],
                    "discount_tiers": [0.05, 0.10, 0.15]
                })
            }
            crate::models::MarketNiche::Inventory => {
                json!({
                    "niche": "Inventory",
                    "features": ["stock_tracking", "warehouse_management", "sku_management"],
                    "reorder_levels": true
                })
            }
            crate::models::MarketNiche::Analytics => {
                json!({
                    "niche": "Analytics",
                    "features": ["reporting", "dashboards", "data_analysis"],
                    "export_formats": ["csv", "json", "pdf"]
                })
            }
            crate::models::MarketNiche::Logistics => {
                json!({
                    "niche": "Logistics",
                    "features": ["shipment_tracking", "route_optimization", "delivery_management"],
                    "integration": "real_time_gps"
                })
            }
            crate::models::MarketNiche::Custom => {
                json!({
                    "niche": "Custom",
                    "features": ["custom_workflows"],
                    "configurable": true
                })
            }
        }
    }
}
