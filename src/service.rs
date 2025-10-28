#![cfg_attr(target_arch = "wasm32", no_main)]

// Import state
mod state;
use crate::state::{AiAgentState, MarketInfo};

use std::sync::Arc;
use async_graphql::{EmptySubscription, Object, Schema, SimpleObject};
use linera_sdk::{
    graphql::GraphQLMutationRoot,
    linera_base_types::WithServiceAbi,
    Service, ServiceRuntime,
};
// use crate instead of `use ai_agent::...` (we're in same package)
use crate::{AiAgentAbi, Operation};

/// GraphQL-friendly struct to expose markets
#[derive(SimpleObject, Clone)]
pub struct MarketSimple {
    pub id: u64,
    pub name: String,
    pub odds: u8,
    pub liquidity: u64,
}

/// The GraphQL service entry point
pub struct AiAgentService {
    state: AiAgentState,
    runtime: Arc<ServiceRuntime<Self>>,
}

/// Generate GraphQL entry points for Linera
linera_sdk::service!(AiAgentService);

impl WithServiceAbi for AiAgentService {
    type Abi = AiAgentAbi;
}

impl Service for AiAgentService {
    type Parameters = ();

    /// Load state when service starts
    async fn new(runtime: ServiceRuntime<Self>) -> Self {
        let state = AiAgentState::load(runtime.root_view_storage_context())
            .await
            .expect("Failed to load state");
        AiAgentService {
            state,
            runtime: Arc::new(runtime),
        }
    }

    /// Handle GraphQL queries
    async fn handle_query(&self, query: Self::Query) -> Self::QueryResponse {
        // Gather market info from MapView
        let mut markets_list = Vec::new();
        let indices = self.state.markets.indices().await.expect("Failed to get market indices");
        for id in indices {
            if let Some(market) = self.state.markets.get(&id).await.expect("View error") {
                markets_list.push(MarketSimple {
                    id,
                    name: market.name.clone(),
                    odds: market.odds,
                    liquidity: market.liquidity,
                });
            }
        }

        // Gather logs
        let logs = self
            .state
            .logs
            .read(..)
            .await
            .expect("Failed to read logs");

        // Build the GraphQL schema
        Schema::build(
            QueryRoot {
                liquidity: *self.state.liquidity.get(),
                markets: markets_list,
                logs,
            },
            Operation::mutation_root(self.runtime.clone()),
            EmptySubscription,
        )
        .finish()
        .execute(query)
        .await
    }
}

/// GraphQL QueryRoot — defines what clients can query
struct QueryRoot {
    liquidity: u64,
    markets: Vec<MarketSimple>,
    logs: Vec<String>,
}

#[Object]
impl QueryRoot {
    async fn liquidity(&self) -> u64 {
        self.liquidity
    }

    async fn markets(&self) -> &Vec<MarketSimple> {
        &self.markets
    }

    async fn logs(&self) -> &Vec<String> {
        &self.logs
    }
}
