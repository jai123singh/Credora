use anchor_lang::prelude::*;

#[error_code]
pub enum LendingError {
    #[msg("Protocol has already been initialized")]
    AlreadyInitialized,
    #[msg("Unauthorized caller - only Credora program can call this function")]
    UnauthorizedCaller,
    #[msg("Insufficient USDC liquidity in the protocol")]
    InsufficientLiquidity,
    #[msg("Insufficient SOL balance in the protocol")]
    InsufficientSOL,
    #[msg("Math overflow error")]
    MathOverflow,
}
