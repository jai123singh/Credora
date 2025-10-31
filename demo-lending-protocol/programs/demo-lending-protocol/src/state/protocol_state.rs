use anchor_lang::prelude::*;

#[account]
#[derive(InitSpace)]
pub struct ProtocolState {
    pub annual_interest_rate_on_collateralised_loan: u8,
    pub collateral_requirement_percentage: u16,
    pub program_usdc_account: Pubkey,
    pub credora_program_address: Pubkey,
    pub is_initialized: bool,
    pub bump: u8,
}
