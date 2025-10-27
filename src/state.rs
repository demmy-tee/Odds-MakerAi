use linera_sdk::views::{
    LogView, MapView, RegisterView, RootView, ViewStorageContext, ViewError,
};
use serde::{Deserialize, Serialize};

/// Represents a single market entry
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MarketInfo {
    pub name: String,
    pub odds: u8,
    pub liquidity: u64,
}

/// Persistent state of the AI Agent contract
#[derive(RootView)]
#[view(context = "ViewStorageContext")]
pub struct AiAgentState {
    /// Total liquidity (u64)
    pub liquidity: RegisterView<u64>,

    /// Map of market ID → MarketInfo
    pub markets: MapView<u64, MarketInfo>,

    /// Sequential logs of actions
    pub logs: LogView<String>,
}

impl AiAgentState {
    /// Load the persisted state from Linera’s context
    pub async fn load(ctx: ViewStorageContext) -> Result<Self, ViewError> {
        AiAgentState::load_from(ctx).await
    }
}
