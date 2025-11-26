use crate::error::TokenLotteryError;
use crate::TokenLottery;
use anchor_lang::prelude::*;

use switchboard_on_demand::accounts::RandomnessAccountData;

pub fn commit_randomness(context: Context<CommitRandomness>) -> Result<()> {
    let clock = Clock::get()?;
    let token_lottery = &mut context.accounts.token_lottery;

    if context.accounts.payer.key() != token_lottery.authority {
        return Err(TokenLotteryError::NotAuthourized.into());
    }

    let randomness_data =
        RandomnessAccountData::parse(context.accounts.randomness_account.data.borrow()).unwrap();

    if randomness_data.seed_slot != clock.slot - 1 {
        return Err(TokenLotteryError::RandomnessAlreadyRevealed.into());
    }

    token_lottery.randomness_account = context.accounts.randomness_account.key();

    Ok(())
}

#[derive(Accounts)]
pub struct CommitRandomness<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(mut, seeds = [b"token_lottery".as_ref()], bump = token_lottery.bump)]
    pub token_lottery: Account<'info, TokenLottery>,

    /// CHECK: This account is checked by the Switchboard smart contract
    pub randomness_account: UncheckedAccount<'info>,

    pub system_program: Program<'info, System>,
}
