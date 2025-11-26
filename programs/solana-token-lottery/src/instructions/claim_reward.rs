use crate::error::TokenLotteryError;
use crate::{token_lottery, TokenLottery};
use crate::{NAME, SYMBOL, URI};
use anchor_lang::{prelude::*, system_program};
use anchor_spl::metadata::{set_and_verify_sized_collection_item, SetAndVerifySizedCollectionItem};
use anchor_spl::token;
use anchor_spl::{
    associated_token::AssociatedToken,
    metadata::{
        create_master_edition_v3, create_metadata_accounts_v3, mpl_token_metadata::types::DataV2,
        CreateMasterEditionV3, CreateMetadataAccountsV3, Metadata, MetadataAccount,
    },
    token_interface::{mint_to, Mint, MintTo, TokenAccount, TokenInterface},
};
use switchboard_on_demand::accounts::RandomnessAccountData;

pub fn claim_reward(context: Context<ClaimReward>) -> Result<()> {
    require!(
        context.accounts.token_lottery.winner_chosen,
        TokenLotteryError::WinnerNotChosen
    );
    require!(
        context
            .accounts
            .ticket_metadata
            .collection
            .as_ref()
            .unwrap()
            .verified,
        TokenLotteryError::CollectionNotVerified
    );
    require!(
        context
            .accounts
            .ticket_metadata
            .collection
            .as_ref()
            .unwrap()
            .key
            == context.accounts.collection_mint.key(),
        TokenLotteryError::IncorrectTicket
    );

    let ticket_name = NAME.to_owned() + &context.accounts.token_lottery.winner.to_string();
    let metadata_name = context.accounts.ticket_metadata.name.replace("\u{0}", "");

    msg!("Ticket name: {}", ticket_name);
    msg!("Metdata name: {}", metadata_name);

    // Check if the winner has the winning ticket
    require!(
        metadata_name == ticket_name,
        TokenLotteryError::IncorrectTicket
    );
    require!(
        context.accounts.destination.amount > 0,
        TokenLotteryError::IncorrectTicket
    );

    **context
        .accounts
        .token_lottery
        .to_account_info()
        .try_borrow_mut_lamports()? -= context.accounts.token_lottery.lottery_pot_amount;
    **context.accounts.payer.try_borrow_mut_lamports()? +=
        context.accounts.token_lottery.lottery_pot_amount;

    context.accounts.token_lottery.lottery_pot_amount = 0;

    Ok(())
}

#[derive(Accounts)]
pub struct ClaimReward<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,

    #[account(
        mut,
        seeds = [b"token_lottery".as_ref()],
        bump = token_lottery.bump,
    )]
    pub token_lottery: Account<'info, TokenLottery>,

    #[account(
        seeds = [token_lottery.winner.to_le_bytes().as_ref()],
        bump,
    )]
    pub ticket_mint: InterfaceAccount<'info, Mint>,

    #[account(
        seeds = [b"collection_mint".as_ref()],
        bump
    )]
    pub collection_mint: InterfaceAccount<'info, Mint>,

    #[account(
        seeds = [b"metadata", token_metadata_program.key().as_ref(), ticket_mint.key().as_ref()],
        bump,
        seeds::program = token_metadata_program.key(),
    )]
    pub ticket_metadata: Account<'info, MetadataAccount>,

    #[account(
        associated_token::mint = ticket_mint,
        associated_token::authority = payer,
        associated_token::token_program = token_program,
    )]
    pub ticket_account: InterfaceAccount<'info, TokenAccount>,

    #[account(
        associated_token::mint = ticket_mint,
        associated_token::authority = payer,
        associated_token::token_program = token_program,
    )]
    pub destination: InterfaceAccount<'info, TokenAccount>,

    #[account(
        seeds = [b"metadata", token_metadata_program.key().as_ref(), collection_mint.key().as_ref()],
        bump,
        seeds::program = token_metadata_program.key(),
    )]
    pub collection_metadata: Account<'info, MetadataAccount>,

    pub token_metadata_program: Program<'info, Metadata>,

    pub token_program: Interface<'info, TokenInterface>,
}
