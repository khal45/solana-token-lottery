use anchor_lang::prelude::*;

#[error_code]
pub enum TokenLotteryError {
    #[msg("Lottery is not open")]
    LotteryNotOpen,
    #[msg("Not authourized")]
    NotAuthourized,
    #[msg("Randomness already revealed")]
    RandomnessAlreadyRevealed,
    #[msg("Incorrect randomness account")]
    IncorrectRandomnessAccount,
    #[msg("Lottery not completed")]
    LotteryNotCompleted,
    #[msg("Winner already chosen")]
    WinnerAlreadyChosen,
    #[msg("Randomness not resolved")]
    RandomnessNotResolved,
    #[msg("Collection not verified")]
    CollectionNotVerified,
    #[msg("Incorrect ticket")]
    IncorrectTicket,
    #[msg("Winner not chosen")]
    WinnerNotChosen,
}
