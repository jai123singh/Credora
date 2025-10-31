use anchor_lang::prelude::*;

#[account]
pub struct State {
    pub public_key_of_the_backend: Pubkey,
    pub is_initialized: bool,
}

#[account]
pub struct DefaulterList {
    pub defaulters: Vec<Pubkey>,
}

#[account]
pub struct WhitelistProtocols {
    pub protocols: Vec<Pubkey>,
}

#[account]
pub struct CredoraWallet {
    pub total_interest_paid_on_collateralised_loan_till_now: u64,
    pub total_interest_paid_on_uncollateralised_loan_till_now: u64,
    pub total_collateralised_loan_taken_till_now: u64,
    pub total_uncollateralised_loan_taken_till_now: u64,
    pub total_ongoing_collateralised_loan: u64,
    pub total_ongoing_uncollateralised_loan: u64,
    pub successful_loan_repayment_count: u64,
    pub credora_wallet_creation_timestamp: i64,
    pub cummulative_cash_inflow: u64,
    pub cummulative_cash_outflow: u64,
    pub total_number_of_transactions: u64,
    pub average_wallet_balance: u64,
    pub last_interest_paid_on_uncollateralised_loan: u64,
    pub credit_score: u64,
    pub uncollateralised_loan_max_limit: u64,
    pub remaining_uncollateralised_loan_limit: u64,
    pub interest_rate_on_uncollateralised_loan: u64,
    pub uniqueness_pda: Pubkey,
    pub is_defaulter: bool,
    pub total_number_of_uncollateralised_loans: u64,
    pub total_number_of_collateralised_loans: u64,
    pub authority: Pubkey,
    pub ata_usdc_account: Pubkey,
    pub last_total_balance_of_credora_wallet: u64,
    pub bump: u8,
}

#[account]
pub struct UniquenessPda {
    pub is_defaulter: bool,
    pub associated_credora_wallet: Pubkey,
}

#[account]
pub struct CollateralisedLoanDetails {
    pub loan_amount_in_usdc: u64,
    pub interest_rate: u64,
    pub starting_time_of_loan: i64,
    pub is_loan_active: bool,
    pub lending_protocol_address: Pubkey,
    pub collateral_requirement_percentage: u16,
    pub usdc_ata_account_of_lending_protocol: Pubkey,
}

#[account]
pub struct UncollateralisedLoanDetails {
    pub loan_amount_in_usdc: u64,
    pub interest_rate: u64,
    pub starting_time_of_loan: i64,
    pub is_loan_active: bool,
    pub lending_protocol_address: Pubkey,
    pub last_timestamp_before_which_loan_has_to_be_payed_back: i64,
    pub usdc_ata_account_of_lending_protocol: Pubkey,
    pub is_loan_defaulted: bool,
}

#[account]
pub struct ProtocolState {
    pub annual_interest_rate_on_collateralised_loan: u8,
    pub collateral_requirement_percentage: u16,
    pub program_usdc_account: Pubkey,
    pub credora_program_address: Pubkey,
    pub is_initialized: bool,
    pub bump: u8,
}