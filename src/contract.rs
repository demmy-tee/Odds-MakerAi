#![cfg_attr(target_arch = "wasm32", no_main)]

mod state;
use crate::state::{AiAgentState, MarketInfo};

// use crate instead of `use ai_agent::...` (we're in same package)
use crate::{AiAgentAbi, Operation};

use linera_sdk::{
    linera_base_types::WithContractAbi,
    Contract, ContractRuntime,
};

/// The main contract logic for the AI Agent.
pub struct AiAgentContract {
    state: AiAgentState,
    runtime: ContractRuntime<Self>,
}

linera_sdk::contract!(AiAgentContract);

impl WithContractAbi for AiAgentContract {
    type Abi = AiAgentAbi;
}

impl Contract for AiAgentContract {
    type Message = ();
    type Parameters = ();
    type InstantiationArgument = u64; // starting liquidity
    type EventValue = ();

    async fn load(runtime: ContractRuntime<Self>) -> Self {
        let state = AiAgentState::load(runtime.root_view_storage_context())
            .await
            .expect("Failed to load state");
        AiAgentContract { state, runtime }
    }

    async fn instantiate(&mut self, argument: Self::InstantiationArgument) {
        // Set initial liquidity value
        self.state.liquidity.set(argument);

        // Record initialization in logs
        self.state
            .logs
            .push(format!("Initialized with liquidity: {}", argument));
    }

    async fn execute_operation(&mut self, operation: Self::Operation) -> Self::Response {
        match operation {
            Operation::AddLiquidity { amount } => {
                let current = *self.state.liquidity.get();
                self.state.liquidity.set(current + amount);

                self.state
                    .logs
                    .push(format!("Added liquidity: {}", amount));
            }

            Operation::CreateMarket {
                id,
                name,
                initial_odds,
                initial_liquidity,
            } => {
                // Similar log entry for market creation
                self.state
                    .logs
                    .push(format!(
                        "Created market {} with odds {}% and liquidity {}",
                        id, initial_odds, initial_liquidity
                    ));
            }

            Operation::UpdateOdds { id, new_odds } => {
                self.state
                    .logs
                    .push(format!("Updated market {} odds to {}%", id, new_odds));
            }

            Operation::LogAction { message } => {
                self.state.logs.push(message);
            }
        }
    }

    async fn execute_message(&mut self, _message: Self::Message) {}

    async fn store(self) {
        // Linera auto-handles persistence; nothing to do here.
    }
}

