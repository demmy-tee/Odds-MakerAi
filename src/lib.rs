use async_graphql::{Request, Response};
use linera_sdk::{
    base::WithContractAbi,
    ServiceAbi,
};
use serde::{Deserialize, Serialize};

/// ABI (Application Binary Interface) connecting contract and service
pub struct AiAgentAbi;

/// Link contract-side operations and response types
impl WithContractAbi for AiAgentAbi {
    type Operation = Operation;
    type Response = ();
}

/// Link service-side query and response types
impl ServiceAbi for AiAgentAbi {
    type Query = Request;
    type QueryResponse = Response;
}

/// All possible operations executable by the contract
#[derive(Debug, Deserialize, Serialize)]
pub enum Operation {
    /// Increase total liquidity
    AddLiquidity { amount: u64 },

    /// Create a new market with given parameters
    CreateMarket {
        id: u64,
        name: String,
        initial_odds: u8,
        initial_liquidity: u64,
    },

    /// Update odds of an existing market
    UpdateOdds { id: u64, new_odds: u8 },

    /// Record a log message
    LogAction { message: String },
}
