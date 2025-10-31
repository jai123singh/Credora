use anchor_lang::prelude::*;

#[error_code]
pub enum ErrorCode {
    #[msg("Unauthorized access")]
    Unauthorized,
    #[msg("Insufficient SOL balance")]
    InsufficientSolBalance,
    #[msg("Insufficient USDC balance")]
    InsufficientUsdcBalance,
    #[msg("Invalid USDC account")]
    InvalidUsdcAccount,
    #[msg("Program already initialized")]
    AlreadyInitialized,
    #[msg("Protocol not whitelisted")]
    ProtocolNotWhitelisted,
    #[msg("User is a defaulter")]
    UserIsDefaulter,
    #[msg("Loan is not active")]
    LoanNotActive,
    #[msg("Loan duration exceeds maximum allowed period")]
    LoanDurationTooLong,
    #[msg("Credit score is insufficient for uncollateralised loan")]
    InsufficientCreditScore,
    #[msg("Loan has not yet defaulted")]
    LoanNotYetDefaulted,
    #[msg("Invalid uniqueness PDA")]
    InvalidUniquenessPda,
}