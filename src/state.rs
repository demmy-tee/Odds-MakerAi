use linera_sdk::views::{
    LogView, MapView, RegisterView, RootView, ViewStorageContext, ViewError,
};
use serde::{Deserialize, Serialize};

/// ─────────────────────────────────────────────────────────────
/// Represents the data structure for one market
/// ─────────────────────────────────────────────────────────────
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MarketInfo {
    pub name: String,      // Market name (e.g., "BTC/ETH")
    pub odds: u8,          // Probability or odds (0–100%)
    pub liquidity: u64,    // Amount of liquidity in this market
}

/// ─────────────────────────────────────────────────────────────
/// Defines the persistent state of the AI Agent app.
/// Everything stored here will live on-chain and persist
/// between contract invocations.
/// ─────────────────────────────────────────────────────────────
#[derive(RootView, Debug)]
#[view(context = "ViewStorageContext")]  // Tells Linera what type of context is used for storage
pub struct AiAgentState {
    /// The total liquidity of the AI agent
    pub liquidity: RegisterView<u64>,

    /// All active markets, keyed by ID
    pub markets: MapView<u64, MarketInfo>,

    /// Action logs for debugging or history tracking
    pub logs: LogView<String>,
}

/// ─────────────────────────────────────────────────────────────
/// Implementation block (methods attached to AiAgentState)
/// ─────────────────────────────────────────────────────────────
impl AiAgentState {
    /// Loads the persistent state from blockchain storage
    pub async fn load(ctx: ViewStorageContext) -> Result<Self, ViewError> {
        // The correct method name is `load_from_root` (not just `load` or `load_from`)
        Self::load_from_root(ctx).await
    }
}
