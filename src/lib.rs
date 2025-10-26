use async_graphql::{Request, Response};
use linera_sdk::{
    graphql::GraphQLMutationRoot,
    linera_base_types::{ContractAbi, ServiceAbi},
};
use serde::{Deserialize, Serialize};

///  Main ABI — connects contract logic (Rust) to Linera microchain
pub struct AiAgentAbi;

/// Define how the contract side (backend) communicates
impl ContractAbi for AiAgentAbi {
    type Operation = Operation;
    type Response = ();
}

/// Define how the service side (frontend / GraphQL API) communicates
impl ServiceAbi for AiAgentAbi {
    type Query = Request;
    type QueryResponse = Response;
}

///  Define all possible actions (operations) the AI Agent can perform
#[derive(Debug, Deserialize, Serialize, GraphQLMutationRoot)]
pub enum Operation {
    /// Add new liquidity to the AI agent’s balance
    AddLiquidity { amount: u64 },

    /// Create a new prediction market with given name and initial odds
    CreateMarket {
        id: u64,
        name: String,
        initial_odds: u8,
        initial_liquidity: u64,
    },

    /// Update odds for an existing market
    UpdateOdds {
        id: u64,
        new_odds: u8,
    },

    /// Record a log or note on-chain
    LogAction {
        message: String,
    },
}
