use crate::{TokenLottery, ANCHOR_DISCRIMINATOR};
use anchor_lang::prelude::*;

pub fn initialize_config(
    context: Context<Initialize>,
    start_time: u64,
    end_time: u64,
    ticket_price: u64,
) -> Result<()> {
    let token_lottery_account = &mut context.accounts.token_lottery;
    // we are saving the bump from the context into the bump field of the token lottery account on chain
    token_lottery_account.bump = context.bumps.token_lottery;
    token_lottery_account.start_time = start_time;
    token_lottery_account.end_time = end_time;
    token_lottery_account.ticket_price = ticket_price;
    token_lottery_account.authority = *context.accounts.payer.key;
    token_lottery_account.lottery_pot_amount = 0;
    token_lottery_account.total_tickets = 0;
    token_lottery_account.randomness_account = Pubkey::default();
    token_lottery_account.winner_chosen = false;

    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        init_if_needed,
        payer = payer,
        space = ANCHOR_DISCRIMINATOR + TokenLottery::INIT_SPACE,
        seeds = [b"token_lottery".as_ref()],
        bump
    )]
    pub token_lottery: Account<'info, TokenLottery>,

    pub system_program: Program<'info, System>,
}
