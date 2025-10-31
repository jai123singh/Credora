use crate::{error::ErrorCode, state::*, utils::*};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct SendSol<'info> {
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
    /// CHECK: Recipient account for SOL transfer
    #[account(mut)]
    pub recipient: UncheckedAccount<'info>,
    pub system_program: Program<'info, System>,
}

pub fn handler(ctx: Context<SendSol>, number_of_lamports: u64) -> Result<()> {
    let credora_wallet_sol_balance = ctx.accounts.credora_wallet.to_account_info().lamports();
    require!(
        credora_wallet_sol_balance >= number_of_lamports,
        ErrorCode::InsufficientSolBalance
    );

    let amount_of_usdc = ctx.accounts.credora_wallet_usdc_ata.amount;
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

    let outflow_amount = number_of_lamports.checked_mul(2).unwrap().checked_div(10).unwrap();
    credora_wallet.cummulative_cash_outflow = credora_wallet
        .cummulative_cash_outflow
        .checked_add(outflow_amount)
        .unwrap();
    credora_wallet.total_number_of_transactions += 1;

    let new_balance = current_total_balance.checked_sub(outflow_amount).unwrap();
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

    **ctx.accounts.credora_wallet.to_account_info().try_borrow_mut_lamports()? -= number_of_lamports;
    **ctx.accounts.recipient.to_account_info().try_borrow_mut_lamports()? += number_of_lamports;

    Ok(())
}