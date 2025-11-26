pub mod constants;
pub mod error;
pub mod instructions;
pub mod state;

use anchor_lang::prelude::*;

pub use constants::*;
use instructions::*;
pub use state::*;

declare_id!("Dh3h4WgjCTp8Jmdsy1vJLoQEKtAkvYD2BqFa5hMgsm9");

#[program]
pub mod solana_token_lottery {
    use super::*;

    pub fn initialize_config(
        context: Context<Initialize>,
        start_time: u64,
        end_time: u64,
        ticket_price: u64,
    ) -> Result<()> {
        instructions::initialize_config(context, start_time, end_time, ticket_price)
    }

    pub fn initialize_lottery(context: Context<InitializeLottery>) -> Result<()> {
        instructions::initialize_lottery(context)
    }

    pub fn buy_ticket(context: Context<BuyTicket>) -> Result<()> {
        instructions::buy_ticket(context)
    }

    pub fn commit_randomness(context: Context<CommitRandomness>) -> Result<()> {
        instructions::commit_randomness(context)
    }

    pub fn reveal_winner(context: Context<RevealWinner>) -> Result<()> {
        instructions::reveal_winner(context)
    }
}
