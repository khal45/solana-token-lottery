use crate::error::TokenLotteryError;
use crate::TokenLottery;
use anchor_lang::prelude::*;
use switchboard_on_demand::accounts::RandomnessAccountData;

pub fn reveal_winner(context: Context<RevealWinner>) -> Result<()> {
    let clock = Clock::get()?;
    let token_lottery = &mut context.accounts.token_lottery;

    if context.accounts.payer.key() != token_lottery.authority {
        return Err(TokenLotteryError::NotAuthourized.into());
    }

    if context.accounts.randomness_account.key() != token_lottery.randomness_account {
        return Err(TokenLotteryError::IncorrectRandomnessAccount.into());
    }

    if clock.slot > token_lottery.end_time {
        return Err(TokenLotteryError::LotteryNotCompleted.into());
    }

    require!(
        !token_lottery.winner_chosen,
        TokenLotteryError::WinnerAlreadyChosen
    );

    let randomness_data =
        RandomnessAccountData::parse(context.accounts.randomness_account.data.borrow()).unwrap();

    let revealed_random_value = randomness_data
        .get_value(clock.slot)
        .map_err(|_| TokenLotteryError::RandomnessNotResolved)?;

    let winner = revealed_random_value[0] as u64 % token_lottery.total_tickets;

    msg!("Winner chosen: {}", winner);

    token_lottery.winner = winner;
    token_lottery.winner_chosen = true;

    Ok(())
}

#[derive(Accounts)]
pub struct RevealWinner<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"token_lottery".as_ref()],
        bump = token_lottery.bump,
    )]
    pub token_lottery: Account<'info, TokenLottery>,

    /// CHECK This account is checked by the Switchboard smart contract
    pub randomness_account: UncheckedAccount<'info>,
}
