use crate::{error::ErrorCode, state::*};
use anchor_lang::prelude::*;

#[derive(Accounts)]
#[instruction(pub_key: Pubkey, count: u64)]
pub struct CheckAndMarkUncollateralisedLoanDefaulter<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        mut,
        seeds = [pub_key.as_ref(), b"uncollateralised_loan", &count.to_le_bytes()],
        bump
    )]
    pub uncollateralised_loan_details: Account<'info, UncollateralisedLoanDetails>,
    #[account(
        mut,
        seeds = [pub_key.as_ref(), b"credora_wallet"],
        bump = credora_wallet.bump
    )]
    pub credora_wallet: Account<'info, CredoraWallet>,
    #[account(
        mut,
        constraint = uniqueness_pda.key() == credora_wallet.uniqueness_pda @ ErrorCode::InvalidUniquenessPda
    )]
    pub uniqueness_pda: Account<'info, UniquenessPda>,
    #[account(
        mut,
        seeds = [b"defaulter_list"],
        bump
    )]
    pub defaulter_list: Account<'info, DefaulterList>,
}

pub fn handler(
    ctx: Context<CheckAndMarkUncollateralisedLoanDefaulter>,
    pub_key: Pubkey,
    count: u64,
) -> Result<()> {
    let uncollateralised_loan_details = &mut ctx.accounts.uncollateralised_loan_details;
    let clock = Clock::get()?;
    require!(
        clock.unix_timestamp >= uncollateralised_loan_details.last_timestamp_before_which_loan_has_to_be_payed_back,
        ErrorCode::LoanNotYetDefaulted
    );

    uncollateralised_loan_details.is_loan_defaulted = true;

    let credora_wallet = &mut ctx.accounts.credora_wallet;
    credora_wallet.is_defaulter = true;
    credora_wallet.credit_score = 0;
    credora_wallet.uncollateralised_loan_max_limit = 0;
    credora_wallet.remaining_uncollateralised_loan_limit = 0;
    credora_wallet.interest_rate_on_uncollateralised_loan = 10000;

    let uniqueness_pda = &mut ctx.accounts.uniqueness_pda;
    uniqueness_pda.is_defaulter = true;

    let defaulter_list = &mut ctx.accounts.defaulter_list;
    defaulter_list.defaulters.push(uniqueness_pda.key());

    Ok(())
}