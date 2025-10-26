#![cfg_attr(target_arch = "wasm32", no_main)]

mod state;
use crate::state::{AiAgentState, MarketInfo};

use linera_sdk::{
    linera_base_types::WithContractAbi,
    Contract, ContractRuntime,
};
use ai_agent::{AiAgentAbi, Operation};

/// The main contract logic for the AI Agent dApp.
pub struct AiAgentContract {
    state: AiAgentState,
    runtime: ContractRuntime<Self>,
}

/// Generate WASM entry points
linera_sdk::contract!(AiAgentContract);

/// Connect this contract to the ABI defined in `lib.rs`
impl WithContractAbi for AiAgentContract {
    type Abi = AiAgentAbi;
}

impl Contract for AiAgentContract {
    type Message = ();
    type Parameters = ();
    type InstantiationArgument = u64; // starting liquidity
    type EventValue = ();

    /// Load persistent state
    async fn load(runtime: ContractRuntime<Self>) -> Self {
        let state = AiAgentState::load(runtime.root_view_storage_context())
            .await
            .expect("Failed to load state");
        AiAgentContract { state, runtime }
    }

    /// Called when the contract is first deployed
    async fn instantiate(&mut self, argument: Self::InstantiationArgument) {
        self.state.liquidity.set(argument);
        self.state
            .logs
            .push(format!("Initialized with liquidity: {}", argument))
            .await
            .expect("Failed to log initialization");
    }

    /// Execute all user-triggered operations
    async fn execute_operation(&mut self, operation: Self::Operation) -> Self::Response {
        match operation {
            // Add liquidity
            Operation::AddLiquidity { amount } => {
                let current = *self.state.liquidity.get();
                self.state.liquidity.set(current + amount);

                self.state
                    .logs
                    .push(format!("Added liquidity: {}", amount))
                    .await
                    .expect("Failed to log AddLiquidity");
            }

            // Create a new prediction market
            Operation::CreateMarket {
                id,
                name,
                initial_odds,
                initial_liquidity,
            } => {
                self.state
                    .markets
                    .insert(
                        &id,
                        MarketInfo {
                            name,
                            odds: initial_odds,
                            liquidity: initial_liquidity,
                        },
                    )
                    .await
                    .expect("Failed to create market");

                self.state
                    .logs
                    .push(format!("Created market {} with odds {}%", id, initial_odds))
                    .await
                    .expect("Failed to log CreateMarket");
            }

            // Update an existing market's odds
            Operation::UpdateOdds { id, new_odds } => {
                if let Some(mut market) = self.state.markets.get_mut(&id).await.expect("View error") {
                    market.odds = new_odds;
                    self.state
                        .markets
                        .insert(&id, market)
                        .await
                        .expect("Failed to update odds");

                    self.state
                        .logs
                        .push(format!("Updated market {} odds to {}%", id, new_odds))
                        .await
                        .expect("Failed to log update");
                } else {
                    self.state
                        .logs
                        .push(format!("Attempted to update non-existent market {}", id))
                        .await
                        .expect("Failed to log missing market");
                }
            }

            // Generic logging operation
            Operation::LogAction { message } => {
                self.state
                    .logs
                    .push(message)
                    .await
                    .expect("Failed to log message");
            }
        }
    }

    /// Not yet used — for cross-chain messages
    async fn execute_message(&mut self, _message: Self::Message) {}

    /// Persist all modified views after execution
    async fn store(mut self) {
        self.state.save().await.expect("Failed to save state");
    }
}
