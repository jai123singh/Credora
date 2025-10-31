use crate::{error::ErrorCode, state::*};
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{Mint, Token, TokenAccount};

#[derive(Accounts)]
#[instruction(sha256_hash: [u8; 32])]
pub struct CreateCredoraWallet<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    /// CHECK: User's public key used for PDA derivation
    pub user: UncheckedAccount<'info>,
    #[account(
        init,
        payer = payer,
        space = 8 + std::mem::size_of::<UniquenessPda>(),
        seeds = [&sha256_hash],
        bump
    )]
    pub uniqueness_pda: Account<'info, UniquenessPda>,
    #[account(
        init,
        payer = payer,
        space = 8 + std::mem::size_of::<CredoraWallet>(),
        seeds = [user.key().as_ref(), b"credora_wallet"],
        bump
    )]
    pub credora_wallet: Account<'info, CredoraWallet>,
    #[account(
        init,
        payer = payer,
        associated_token::mint = usdc_mint,
        associated_token::authority = credora_wallet
    )]
    pub credora_wallet_usdc_ata: Account<'info, TokenAccount>,
    pub usdc_mint: Account<'info, Mint>,
    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<CreateCredoraWallet>, sha256_hash: [u8; 32]) -> Result<()> {
    let uniqueness_pda = &mut ctx.accounts.uniqueness_pda;
    let credora_wallet = &mut ctx.accounts.credora_wallet;
    let clock = Clock::get()?;

    uniqueness_pda.is_defaulter = false;
    uniqueness_pda.associated_credora_wallet = credora_wallet.key();

    credora_wallet.total_interest_paid_on_collateralised_loan_till_now = 0;
    credora_wallet.total_interest_paid_on_uncollateralised_loan_till_now = 0;
    credora_wallet.total_collateralised_loan_taken_till_now = 0;
    credora_wallet.total_uncollateralised_loan_taken_till_now = 0;
    credora_wallet.total_ongoing_collateralised_loan = 0;
    credora_wallet.total_ongoing_uncollateralised_loan = 0;
    credora_wallet.successful_loan_repayment_count = 0;
    credora_wallet.credora_wallet_creation_timestamp = clock.unix_timestamp;
    credora_wallet.cummulative_cash_inflow = 0;
    credora_wallet.cummulative_cash_outflow = 0;
    credora_wallet.total_number_of_transactions = 0;
    credora_wallet.average_wallet_balance = 0;
    credora_wallet.last_interest_paid_on_uncollateralised_loan = 0;
    credora_wallet.credit_score = 50;
    credora_wallet.uncollateralised_loan_max_limit = 0;
    credora_wallet.remaining_uncollateralised_loan_limit = 0;
    credora_wallet.interest_rate_on_uncollateralised_loan = 5050;
    credora_wallet.uniqueness_pda = uniqueness_pda.key();
    credora_wallet.is_defaulter = false;
    credora_wallet.total_number_of_uncollateralised_loans = 0;
    credora_wallet.total_number_of_collateralised_loans = 0;
    credora_wallet.authority = ctx.accounts.user.key();
    credora_wallet.ata_usdc_account = ctx.accounts.credora_wallet_usdc_ata.key();
    credora_wallet.last_total_balance_of_credora_wallet = 0;
    credora_wallet.bump = ctx.bumps.credora_wallet;

    Ok(())
}