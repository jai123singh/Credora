use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

use crate::state::LoanAccount;
use crate::errors::CustomError;

#[derive(Accounts)]
pub struct RepayCollateralLoan<'info> {
    #[account(mut)]
    pub borrower: Signer<'info>,

    /// Loan data PDA of the borrower
    #[account(
        mut,
        seeds = [b"loan", borrower.key().as_ref()],
        bump,
        constraint = loan_account.is_active == true @ CustomError::NoActiveLoan
    )]
    pub loan_account: Account<'info, LoanAccount>,

    /// Borrower’s token account (from which repayment will be made)
    #[account(mut)]
    pub borrower_token_account: Account<'info, TokenAccount>,

    /// Vault token account (where repayment will go)
    #[account(mut)]
    pub vault_token_account: Account<'info, TokenAccount>,

    /// Collateral token account (program-owned, to be returned)
    #[account(mut)]
    pub collateral_account: Account<'info, TokenAccount>,

    /// Borrower's token account to receive collateral back
    #[account(mut)]
    pub borrower_collateral_account: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

pub fn repay_collateral_loan_handler(
    ctx: Context<RepayCollateralLoan>,
    repay_amount: u64,
) -> Result<()> {
    let loan_account = &mut ctx.accounts.loan_account;

    require!(
        loan_account.amount >= repay_amount,
        CustomError::RepayAmountExceedsLoan
    );

    // 💸 Transfer repayment from borrower → vault
    let repay_cpi_accounts = Transfer {
        from: ctx.accounts.borrower_token_account.to_account_info(),
        to: ctx.accounts.vault_token_account.to_account_info(),
        authority: ctx.accounts.borrower.to_account_info(),
    };
    let repay_cpi_ctx =
        CpiContext::new(ctx.accounts.token_program.to_account_info(), repay_cpi_accounts);
    token::transfer(repay_cpi_ctx, repay_amount)?;

    // 🪙 Return collateral to borrower
    let return_cpi_accounts = Transfer {
        from: ctx.accounts.collateral_account.to_account_info(),
        to: ctx.accounts.borrower_collateral_account.to_account_info(),
        authority: ctx.accounts.borrower.to_account_info(), // use PDA authority in real version
    };
    let return_cpi_ctx =
        CpiContext::new(ctx.accounts.token_program.to_account_info(), return_cpi_accounts);
    token::transfer(return_cpi_ctx, loan_account.collateral_amount)?;

    // 🧾 Mark loan as repaid
    loan_account.is_active = false;
    loan_account.amount = 0;
    loan_account.collateral_amount = 0;

    msg!(
        "✅ Collateral loan repaid by {}. Collateral returned.",
        ctx.accounts.borrower.key()
    );

    Ok(())
}
