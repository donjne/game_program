use super::*;

#[error_code]
pub enum GameError {
    #[msg("Insufficient funds in house wallet to accept bet")]
    InsufficientHouseFunds,
    
    #[msg("Insufficient funds for operation")]
    InsufficientFunds,
    
    #[msg("Math operation overflow")]
    MathOverflow,
    
    #[msg("Math operation underflow")]
    MathUnderflow,

    #[msg("Bet has not been revealed yet")]
    BetNotRevealed,
    
    #[msg("Bet has not been resolved yet")]
    BetNotResolved,
    
    #[msg("Bet already resolved")]
    BetAlreadyResolved,
    
    #[msg("Invalid player choice - must be between 0 and N-1")]
    InvalidChoice,
    
    #[msg("Invalid bet amount - must be between min and max")]
    InvalidBetAmount,

    #[msg("Invalid randomness account data")]
    InvalidRandomnessAccount,
    
    #[msg("Invalid randomness commitment - seed_slot must be current_slot - 1")]
    InvalidRandomnessCommitment,
    
    #[msg("Randomness has not been resolved yet")]
    RandomnessNotResolved,
    
    #[msg("Randomness account must be owned by Switchboard program")]
    InvalidRandomnessAccountOwner,
    
    #[msg("Randomness already revealed for this bet")]
    RandomnessAlreadyRevealed,

    #[msg("Unauthorized: Only admin can perform this action")]
    UnauthorizedAdmin,
    
    #[msg("Unauthorized: Only bet owner can perform this action")]
    UnauthorizedPlayer,

    #[msg("Game is not currently active")]
    GameInactive,
    
    #[msg("Payout calculation error")]
    PayoutCalculationError,

    #[msg("Invalid game parameters")]
    InvalidGameParameters,

    #[msg("Unauthorized: Only authority can perform this action")]
    InvalidTokenAccountOwner,

    #[msg("Invalid token mint")]
    InvalidTokenMint,

    #[msg("Invalid token account")]
    InvalidTokenAccount,

    #[msg("Invalid game config account")]
    InvalidGameConfig,

    #[msg("Invalid house wallet account")]
    InvalidHouseWallet,
}