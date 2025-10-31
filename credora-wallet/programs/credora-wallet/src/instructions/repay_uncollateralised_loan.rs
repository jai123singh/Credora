use crate::{error::ErrorCode, state::*, utils::*};
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

#[derive(Accounts)]
#[instruction(count: u64)]
pub struct RepayUncollateralisedLoan<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        mut,
        seeds = [user.key().as_ref(), b"credora_wallet"],
        bump = credora_wallet.bump,
        constraint = credora_wallet.authority == user.key() @ ErrorCode::Unauthorized
    )]
    pub credora_wallet: Account<'info, CredoraWallet>,
    #[account(
        mut,
        constraint = credora_wallet_usdc_ata.key() == credora_wallet.ata_usdc_account @ ErrorCode::InvalidUsdcAccount
    )]
    pub credora_wallet_usdc_ata: Account<'info, TokenAccount>,
    #[account(
        mut,
        seeds = [user.key().as_ref(), b"uncollateralised_loan", &count.to_le_bytes()],
        bump,
        constraint = uncollateralised_loan_details.is_loan_active @ ErrorCode::LoanNotActive
    )]
    pub uncollateralised_loan_details: Account<'info, UncollateralisedLoanDetails>,
    #[account(
        mut,
        constraint = protocol_usdc_ata.key() == uncollateralised_loan_details.usdc_ata_account_of_lending_protocol @ ErrorCode::InvalidUsdcAccount
    )]
    pub protocol_usdc_ata: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<RepayUncollateralisedLoan>, count: u64) -> Result<()> {
    let uncollateralised_loan_details = &mut ctx.accounts.uncollateralised_loan_details;
    require!(
        uncollateralised_loan_details.is_loan_active,
        ErrorCode::LoanNotActive
    );

    let principal_loan_amount_in_usdc = uncollateralised_loan_details.loan_amount_in_usdc;
    let interest_rate = uncollateralised_loan_details.interest_rate;
    let starting_time_of_loan = uncollateralised_loan_details.starting_time_of_loan;

    let clock = Clock::get()?;
    let number_of_seconds_in_one_year = 31536000_u64;
    let time_elapsed = (clock.unix_timestamp - starting_time_of_loan) as u64;
    let interest_on_loan_in_usdc = principal_loan_amount_in_usdc
        .checked_mul(interest_rate)
        .unwrap()
        .checked_mul(time_elapsed)
        .unwrap()
        .checked_div(number_of_seconds_in_one_year)
        .unwrap()
        .checked_div(10000)
        .unwrap();

    let total_amount_to_be_paid_to_protocol = principal_loan_amount_in_usdc
        .checked_add(interest_on_loan_in_usdc)
        .unwrap();

    uncollateralised_loan_details.is_loan_active = false;

    let credora_wallet = &mut ctx.accounts.credora_wallet;
    require!(!credora_wallet.is_defaulter, ErrorCode::UserIsDefaulter);

    let credora_wallet_usdc_balance = ctx.accounts.credora_wallet_usdc_ata.amount;
    require!(
        credora_wallet_usdc_balance >= total_amount_to_be_paid_to_protocol,
        ErrorCode::InsufficientUsdcBalance
    );

    credora_wallet.total_interest_paid_on_uncollateralised_loan_till_now = credora_wallet
        .total_interest_paid_on_uncollateralised_loan_till_now
        .checked_add(interest_on_loan_in_usdc)
        .unwrap();
    credora_wallet.total_uncollateralised_loan_taken_till_now = credora_wallet
        .total_uncollateralised_loan_taken_till_now
        .checked_add(principal_loan_amount_in_usdc)
        .unwrap();
    credora_wallet.total_ongoing_uncollateralised_loan = credora_wallet
        .total_ongoing_uncollateralised_loan
        .checked_sub(principal_loan_amount_in_usdc)
        .unwrap();
    credora_wallet.successful_loan_repayment_count += 1;
    credora_wallet.total_number_of_transactions += 1;
    credora_wallet.last_interest_paid_on_uncollateralised_loan = interest_on_loan_in_usdc;

    update_credit_score(credora_wallet)?;
    update_limits(credora_wallet)?;
    update_interest_rate_on_uncollateralised_loan(credora_wallet)?;

    let bump = credora_wallet.bump;
    let user_key = ctx.accounts.user.key();
    let seeds = &[user_key.as_ref(), b"credora_wallet".as_ref(), &[bump]];
    let signer_seeds = &[&seeds[..]];

    let cpi_accounts = Transfer {
        from: ctx.accounts.credora_wallet_usdc_ata.to_account_info(),
        to: ctx.accounts.protocol_usdc_ata.to_account_info(),
        authority: ctx.accounts.credora_wallet.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer_seeds);
    token::transfer(cpi_ctx, total_amount_to_be_paid_to_protocol)?;

    Ok(())
}