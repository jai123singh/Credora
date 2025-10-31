use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};
use crate::state::*;
use crate::errors::*;

pub fn get_collateralised_loan(
    ctx: Context<GetCollateralisedLoan>,
    amount_of_sol_deposited: u64,
) -> Result<()> {
    let protocol_state = &ctx.accounts.protocol_state;

    let collateral_value_usdc = amount_of_sol_deposited
        .checked_mul(2)
        .ok_or(LendingError::MathOverflow)?
        .checked_div(10)
        .ok_or(LendingError::MathOverflow)?;

    let loan_amount_usdc = collateral_value_usdc
        .checked_div(2)
        .ok_or(LendingError::MathOverflow)?;

    let program_usdc_balance = ctx.accounts.program_usdc_account.amount;
    require!(
        program_usdc_balance >= loan_amount_usdc,
        LendingError::InsufficientLiquidity
    );

    let seeds = &[b"protocol_state".as_ref(), &[protocol_state.bump]];
    let signer = &[&seeds[..]];

    let cpi_accounts = Transfer {
        from: ctx.accounts.program_usdc_account.to_account_info(),
        to: ctx.accounts.pda_ata_account.to_account_info(),
        authority: ctx.accounts.protocol_state.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer);

    token::transfer(cpi_ctx, loan_amount_usdc)?;

    msg!("Collateralised loan issued: {} USDC", loan_amount_usdc);
    msg!("Collateral deposited: {} SOL", amount_of_sol_deposited);

    Ok(())
}

#[derive(Accounts)]
pub struct GetCollateralisedLoan<'info> {
    #[account(
        seeds = [b"protocol_state"],
        bump = protocol_state.bump,
    )]
    pub protocol_state: Account<'info, ProtocolState>,

    #[account(mut)]
    pub program_usdc_account: Account<'info, TokenAccount>,

    #[account(mut)]
    pub pda_ata_account: Account<'info, TokenAccount>,

    /// CHECK:
    pub credora_program: AccountInfo<'info>,

    pub token_program: Program<'info, Token>,
}
