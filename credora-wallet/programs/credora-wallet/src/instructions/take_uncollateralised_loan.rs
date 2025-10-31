use crate::{error::ErrorCode, state::*, utils::*};
use anchor_lang::solana_program::instruction::{AccountMeta, Instruction};
use anchor_lang::solana_program::program::invoke;
use anchor_lang::prelude::*;
use anchor_spl::token::TokenAccount;

#[derive(Accounts)]
pub struct TakeUncollateralisedLoan<'info> {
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
        init,
        payer = user,
        space = 8 + std::mem::size_of::<UncollateralisedLoanDetails>(),
        seeds = [user.key().as_ref(), b"uncollateralised_loan", &(credora_wallet.total_number_of_uncollateralised_loans + 1).to_le_bytes()],
        bump
    )]
    pub uncollateralised_loan_details: Account<'info, UncollateralisedLoanDetails>,
    #[account(
        seeds = [b"whitelist_protocols"],
        bump
    )]
    pub whitelist_protocols: Account<'info, WhitelistProtocols>,
    /// CHECK: Lending protocol program
    pub lending_protocol: UncheckedAccount<'info>,
    #[account(mut)]
    pub protocol_state: Account<'info, ProtocolState>,
    #[account(mut)]
    pub program_usdc_account: Account<'info, TokenAccount>,
    /// CHECK: This is the Credora program itself
    pub credora_program: UncheckedAccount<'info>,
    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<TakeUncollateralisedLoan>,
    amount_of_usdc_loan_required: u64,
    amount_of_time_within_which_the_loan_will_be_payed_back: i64,
) -> Result<()> {
    require!(
        amount_of_time_within_which_the_loan_will_be_payed_back <= 157680000,
        ErrorCode::LoanDurationTooLong
    );

    let whitelist = &ctx.accounts.whitelist_protocols;
    require!(
        whitelist.protocols.contains(&ctx.accounts.lending_protocol.key()),
        ErrorCode::ProtocolNotWhitelisted
    );

    let credora_wallet = &mut ctx.accounts.credora_wallet;
    require!(!credora_wallet.is_defaulter, ErrorCode::UserIsDefaulter);
    require!(
        credora_wallet.credit_score >= 850,
        ErrorCode::InsufficientCreditScore
    );

    let clock = Clock::get()?;
    let uncollateralised_loan_details = &mut ctx.accounts.uncollateralised_loan_details;

    uncollateralised_loan_details.loan_amount_in_usdc = amount_of_usdc_loan_required;
    uncollateralised_loan_details.interest_rate = credora_wallet.interest_rate_on_uncollateralised_loan;
    uncollateralised_loan_details.starting_time_of_loan = clock.unix_timestamp;
    uncollateralised_loan_details.is_loan_active = true;
    uncollateralised_loan_details.lending_protocol_address = ctx.accounts.lending_protocol.key();
    uncollateralised_loan_details.last_timestamp_before_which_loan_has_to_be_payed_back =
        amount_of_time_within_which_the_loan_will_be_payed_back + clock.unix_timestamp;
    uncollateralised_loan_details.usdc_ata_account_of_lending_protocol = ctx.accounts.program_usdc_account.key();
    uncollateralised_loan_details.is_loan_defaulted = false;

    credora_wallet.total_ongoing_uncollateralised_loan = credora_wallet
        .total_ongoing_uncollateralised_loan
        .checked_add(amount_of_usdc_loan_required)
        .unwrap();
    credora_wallet.total_number_of_transactions += 1;
    credora_wallet.total_number_of_uncollateralised_loans += 1;

    update_credit_score(credora_wallet)?;
    update_limits(credora_wallet)?;
    update_interest_rate_on_uncollateralised_loan(credora_wallet)?;

    invoke(
        &Instruction {
            program_id: ctx.accounts.lending_protocol.key(),
            accounts: vec![
                AccountMeta::new_readonly(ctx.accounts.protocol_state.key(), false),
                AccountMeta::new(ctx.accounts.program_usdc_account.key(), false),
                AccountMeta::new(ctx.accounts.credora_wallet_usdc_ata.key(), false),
                AccountMeta::new_readonly(ctx.accounts.credora_program.key(), false),
                AccountMeta::new_readonly(ctx.accounts.token_program.key(), false),
            ],
            data: {
                let mut data = vec![0x1a, 0x2b, 0x3c, 0x4d, 0x5e, 0x6f, 0x7a, 0x8b];
                data.extend_from_slice(&amount_of_usdc_loan_required.to_le_bytes());
                data
            },
        },
        &[
            ctx.accounts.protocol_state.to_account_info(),
            ctx.accounts.program_usdc_account.to_account_info(),
            ctx.accounts.credora_wallet_usdc_ata.to_account_info(),
            ctx.accounts.credora_program.to_account_info(),
            ctx.accounts.token_program.to_account_info(),
        ],
    )?;

    Ok(())
}