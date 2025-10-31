use crate::{error::ErrorCode, state::*, utils::*};
use anchor_lang::solana_program::instruction::{AccountMeta, Instruction};
use anchor_lang::solana_program::program::invoke;
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

#[derive(Accounts)]
#[instruction(count: u64)]
pub struct RepayCollateralisedLoan<'info> {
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
        seeds = [user.key().as_ref(), b"collateralised_loan", &count.to_le_bytes()],
        bump,
        constraint = collateralised_loan_details.is_loan_active @ ErrorCode::LoanNotActive
    )]
    pub collateralised_loan_details: Account<'info, CollateralisedLoanDetails>,
    #[account(mut)]
    pub protocol_state: Account<'info, ProtocolState>,
    #[account(
        mut,
        constraint = protocol_usdc_ata.key() == collateralised_loan_details.usdc_ata_account_of_lending_protocol @ ErrorCode::InvalidUsdcAccount
    )]
    pub protocol_usdc_ata: Account<'info, TokenAccount>,
    /// CHECK: This is the Credora program itself
    pub credora_program: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<RepayCollateralisedLoan>, count: u64) -> Result<()> {
    let collateralised_loan_details = &mut ctx.accounts.collateralised_loan_details;
    let principal_loan_amount_in_usdc = collateralised_loan_details.loan_amount_in_usdc;
    let interest_rate = collateralised_loan_details.interest_rate;
    let starting_time_of_loan = collateralised_loan_details.starting_time_of_loan;
    let collateral_requirement_percentage = collateralised_loan_details.collateral_requirement_percentage;
    let lending_protocol_address = collateralised_loan_details.lending_protocol_address;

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

    collateralised_loan_details.is_loan_active = false;

    let amount_of_sol_that_lending_protocol_will_return = principal_loan_amount_in_usdc
        .checked_mul(5)
        .unwrap()
        .checked_mul(collateral_requirement_percentage as u64)
        .unwrap()
        .checked_div(100)
        .unwrap();

    let credora_wallet = &mut ctx.accounts.credora_wallet;
    let credora_wallet_usdc_balance = ctx.accounts.credora_wallet_usdc_ata.amount;
    require!(
        credora_wallet_usdc_balance >= total_amount_to_be_paid_to_protocol,
        ErrorCode::InsufficientUsdcBalance
    );

    credora_wallet.total_interest_paid_on_collateralised_loan_till_now = credora_wallet
        .total_interest_paid_on_collateralised_loan_till_now
        .checked_add(interest_on_loan_in_usdc)
        .unwrap();
    credora_wallet.total_collateralised_loan_taken_till_now = credora_wallet
        .total_collateralised_loan_taken_till_now
        .checked_add(principal_loan_amount_in_usdc)
        .unwrap();
    credora_wallet.total_ongoing_collateralised_loan = credora_wallet
        .total_ongoing_collateralised_loan
        .checked_sub(principal_loan_amount_in_usdc)
        .unwrap();
    credora_wallet.successful_loan_repayment_count += 1;
    credora_wallet.total_number_of_transactions += 1;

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

    invoke(
        &Instruction {
            program_id: lending_protocol_address,
            accounts: vec![
                AccountMeta::new(ctx.accounts.protocol_state.key(), false),
                AccountMeta::new(ctx.accounts.credora_wallet.key(), false),
                AccountMeta::new_readonly(ctx.accounts.credora_program.key(), false),
                AccountMeta::new_readonly(ctx.accounts.system_program.key(), false),
            ],
            data: {
                let mut data = vec![0x2f, 0x8a, 0x6c, 0x3d, 0x1e, 0x9b, 0x4f, 0x7a];
                data.extend_from_slice(&amount_of_sol_that_lending_protocol_will_return.to_le_bytes());
                data
            },
        },
        &[
            ctx.accounts.protocol_state.to_account_info(),
            ctx.accounts.credora_wallet.to_account_info(),
            ctx.accounts.credora_program.to_account_info(),
            ctx.accounts.system_program.to_account_info(),
        ],
    )?;

    Ok(())
}