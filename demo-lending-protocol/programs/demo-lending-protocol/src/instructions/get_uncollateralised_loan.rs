use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Mint, Transfer};

use crate::state::{UserCreditInfo, LoanAccount};
use crate::errors::CustomError;

#[derive(Accounts)]
pub struct GetUncollateralisedLoan<'info> {
    /// The borrower taking the loan
    #[account(mut)]
    pub borrower: Signer<'info>,

    /// Loan data PDA storing user's active loan info
    #[account(
        init_if_needed,
        payer = borrower,
        space = 8 + std::mem::size_of::<LoanAccount>(),
        seeds = [b"loan", borrower.key().as_ref()],
        bump
    )]
    pub loan_account: Account<'info, LoanAccount>,

    /// The vault holding protocol funds
    #[account(mut)]
    pub vault_token_account: Account<'info, TokenAccount>,

    /// The borrower's token account to receive the loan
    #[account(mut)]
    pub borrower_token_account: Account<'info, TokenAccount>,

    /// User’s credit info PDA (already created when user registered)
    #[account(
        mut,
        seeds = [b"credit_info", borrower.key().as_ref()],
        bump
    )]
    pub user_credit_info: Account<'info, UserCreditInfo>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
}

pub fn get_uncollateralised_loan_handler(
    ctx: Context<GetUncollateralisedLoan>,
    amount: u64,
) -> Result<()> {
    let borrower = &ctx.accounts.borrower;
    let credit_info = &ctx.accounts.user_credit_info;
    let loan_account = &mut ctx.accounts.loan_account;

    // 🧮 Check credit score
    require!(
        credit_info.credit_score > 700,
        CustomError::InsufficientCreditScore
    );

    // 🏦 Transfer tokens from vault → borrower
    let cpi_accounts = Transfer {
        from: ctx.accounts.vault_token_account.to_account_info(),
        to: ctx.accounts.borrower_token_account.to_account_info(),
        authority: borrower.to_account_info(), // can change to PDA if vault is program-owned
    };
    let cpi_ctx = CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts);
    token::transfer(cpi_ctx, amount)?;

    // 🧾 Update loan data
    loan_account.borrower = borrower.key();
    loan_account.amount = amount;
    loan_account.loan_type = "Uncollateralised".to_string();
    loan_account.is_active = true;

    msg!("✅ Uncollateralised loan of {} granted to {}", amount, borrower.key());
    Ok(())
}
