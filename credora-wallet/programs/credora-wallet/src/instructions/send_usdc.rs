use crate::{error::ErrorCode, state::*, utils::*};
use anchor_lang::prelude::*;
use anchor_spl::token::{self, Token, TokenAccount, Transfer};

#[derive(Accounts)]
pub struct SendUsdc<'info> {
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
    #[account(mut)]
    pub recipient_usdc_ata: Account<'info, TokenAccount>,
    pub token_program: Program<'info, Token>,
}

pub fn handler(ctx: Context<SendUsdc>, usdc_amt_to_be_sent: u64) -> Result<()> {
    let amount_of_usdc = ctx.accounts.credora_wallet_usdc_ata.amount;
    require!(
        amount_of_usdc >= usdc_amt_to_be_sent,
        ErrorCode::InsufficientUsdcBalance
    );

    let credora_wallet_sol_balance = ctx.accounts.credora_wallet.to_account_info().lamports();
    let credora_wallet = &mut ctx.accounts.credora_wallet;
    let sol_value_in_usdc = credora_wallet_sol_balance.checked_mul(2).unwrap().checked_div(10).unwrap();
    let current_total_balance = amount_of_usdc.checked_add(sol_value_in_usdc).unwrap();

    if credora_wallet.last_total_balance_of_credora_wallet < current_total_balance {
        let inflow = current_total_balance
            .checked_sub(credora_wallet.last_total_balance_of_credora_wallet)
            .unwrap();
        credora_wallet.cummulative_cash_inflow = credora_wallet
            .cummulative_cash_inflow
            .checked_add(inflow)
            .unwrap();
    }

    credora_wallet.cummulative_cash_outflow = credora_wallet
        .cummulative_cash_outflow
        .checked_add(usdc_amt_to_be_sent)
        .unwrap();
    credora_wallet.total_number_of_transactions += 1;

    let new_balance = current_total_balance.checked_sub(usdc_amt_to_be_sent).unwrap();
    credora_wallet.average_wallet_balance = credora_wallet
        .average_wallet_balance
        .checked_mul(90)
        .unwrap()
        .checked_add(new_balance.checked_mul(10).unwrap())
        .unwrap()
        .checked_div(100)
        .unwrap();
    credora_wallet.last_total_balance_of_credora_wallet = new_balance;

    update_credit_score(credora_wallet)?;
    update_limits(credora_wallet)?;
    update_interest_rate_on_uncollateralised_loan(credora_wallet)?;

    let bump = credora_wallet.bump;
    let user_key = ctx.accounts.user.key();
    let seeds = &[user_key.as_ref(), b"credora_wallet".as_ref(), &[bump]];
    let signer_seeds = &[&seeds[..]];

    let cpi_accounts = Transfer {
        from: ctx.accounts.credora_wallet_usdc_ata.to_account_info(),
        to: ctx.accounts.recipient_usdc_ata.to_account_info(),
        authority: ctx.accounts.credora_wallet.to_account_info(),
    };
    let cpi_program = ctx.accounts.token_program.to_account_info();
    let cpi_ctx = CpiContext::new_with_signer(cpi_program, cpi_accounts, signer_seeds);
    token::transfer(cpi_ctx, usdc_amt_to_be_sent)?;

    Ok(())
}