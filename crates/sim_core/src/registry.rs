use bevy_ecs::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

use crate::types::*;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductDefinition {
    pub id: ProductId,
    pub name: String,
    pub category: ProductCategory,
    pub base_price: f64,
    pub base_need: Option<NeedType>,
    pub substitutes: Vec<(ProductId, f64)>,
    pub storage_cost_per_unit: f64,
    pub spoilage_rate: f64,
    pub transport_type: TransportType,
    pub strategic_importance: f64,
    pub military_use: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecipeDefinition {
    pub id: RecipeId,
    pub name: String,
    pub inputs: Vec<(ProductId, f64)>,
    pub outputs: Vec<(ProductId, f64)>,
    pub labor_required: f64,
    pub energy_required: f64,
    pub production_time_ticks: u32,
    pub facility_type: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NeedType {
    Food,
    Water,
    Housing,
    Healthcare,
    Safety,
    Social,
    Status,
    Meaning,
}

#[derive(Resource, Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProductRegistry {
    pub products: HashMap<ProductId, ProductDefinition>,
}

impl ProductRegistry {
    pub fn register(&mut self, product: ProductDefinition) {
        self.products.insert(product.id, product);
    }

    pub fn get(&self, id: ProductId) -> Option<&ProductDefinition> {
        self.products.get(&id)
    }
}

#[derive(Resource, Debug, Clone, Default, Serialize, Deserialize)]
pub struct RecipeRegistry {
    pub recipes: HashMap<RecipeId, RecipeDefinition>,
}

impl RecipeRegistry {
    pub fn register(&mut self, recipe: RecipeDefinition) {
        self.recipes.insert(recipe.id, recipe);
    }

    pub fn get(&self, id: RecipeId) -> Option<&RecipeDefinition> {
        self.recipes.get(&id)
    }

    pub fn recipes_for_product(&self, product_id: ProductId) -> Vec<&RecipeDefinition> {
        self.recipes
            .values()
            .filter(|r| r.outputs.iter().any(|(pid, _)| *pid == product_id))
            .collect()
    }
}
