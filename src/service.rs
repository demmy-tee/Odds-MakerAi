#![cfg_attr(target_arch = "wasm32", no_main)]

mod state;
use crate::state::{AiAgentState, MarketInfo};

use std::sync::Arc;
use async_graphql::{EmptySubscription, Object, Schema, SimpleObject};
use linera_sdk::{
    graphql::GraphQLMutationRoot,
    linera_base_types::WithServiceAbi,
    Service, ServiceRuntime,
};
use crate::{AiAgentAbi, Operation}; // use crate::

#[derive(SimpleObject, Clone)]
pub struct MarketSimple {
    pub id: u64,
    pub name: String,
    pub odds: u8,
    pub liquidity: u64,
}

pub struct AiAgentService {
    state: AiAgentState,
    runtime: Arc<ServiceRuntime<Self>>,
}

linera_sdk::service!(AiAgentService);

impl WithServiceAbi for AiAgentService {
    type Abi = AiAgentAbi;
}

impl Service for AiAgentService {
    type Parameters = ();

    async fn new(runtime: ServiceRuntime<Self>) -> Self {
        let state = AiAgentState::load(runtime.root_view_storage_context())
            .await
            .expect("Failed to load state");
        AiAgentService {
            state,
            runtime: Arc::new(runtime),
        }
    }

    async fn handle_query(&self, query: Self::Query) -> Self::QueryResponse {
        // Build markets list by iterating indices
        let mut markets_list = Vec::new();
        let indices = self.state.markets.indices().expect("Failed to get market indices");
        for id in indices {
            if let Some(market) = self.state.markets.get(&id).expect("View error") {
                markets_list.push(MarketSimple {
                    id,
                    name: market.name.clone(),
                    odds: market.odds,
                    liquidity: market.liquidity,
                });
            }
        }

        // Read logs: LogView::read requires a range argument (compiler error indicated missing arg)
        // Use RangeFull `..` to read all logs (this depends on your SDK accepting RangeFull).
        let logs = self
            .state
            .logs
            .read(..)
            .expect("Failed to read logs");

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
