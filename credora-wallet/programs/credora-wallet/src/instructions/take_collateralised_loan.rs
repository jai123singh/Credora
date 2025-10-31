use crate::{error::ErrorCode, state::*, utils::*};
use anchor_lang::solana_program::instruction::{AccountMeta, Instruction};
use anchor_lang::solana_program::program::invoke;
use anchor_lang::prelude::*;
use anchor_spl::token::TokenAccount;

#[derive(Accounts)]
pub struct TakeCollateralisedLoan<'info> {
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
        space = 8 + std::mem::size_of::<CollateralisedLoanDetails>(),
        seeds = [user.key().as_ref(), b"collateralised_loan", &(credora_wallet.total_number_of_collateralised_loans + 1).to_le_bytes()],
        bump
    )]
    pub collateralised_loan_details: Account<'info, CollateralisedLoanDetails>,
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
    ctx: Context<TakeCollateralisedLoan>,
    amount_of_usdc_loan_required: u64,
) -> Result<()> {
    let whitelist = &ctx.accounts.whitelist_protocols;
    let protocol_state = &ctx.accounts.protocol_state;
    require!(
        whitelist.protocols.contains(&ctx.accounts.lending_protocol.key()),
        ErrorCode::ProtocolNotWhitelisted
    );
    require!(
        !ctx.accounts.credora_wallet.is_defaulter,
        ErrorCode::UserIsDefaulter
    );

    let annual_interest_rate_on_collateralised_loan =
        protocol_state.annual_interest_rate_on_collateralised_loan;
    let collateral_requirement_percentage = protocol_state.collateral_requirement_percentage;
    let collateralised_loan_details = &mut ctx.accounts.collateralised_loan_details;

    collateralised_loan_details.loan_amount_in_usdc = amount_of_usdc_loan_required;
    collateralised_loan_details.interest_rate = (annual_interest_rate_on_collateralised_loan as u64)
        .checked_mul(100)
        .unwrap();
    let clock = Clock::get()?;
    collateralised_loan_details.starting_time_of_loan = clock.unix_timestamp;
    collateralised_loan_details.is_loan_active = true;
    collateralised_loan_details.lending_protocol_address = ctx.accounts.lending_protocol.key();
    collateralised_loan_details.collateral_requirement_percentage = collateral_requirement_percentage;
    collateralised_loan_details.usdc_ata_account_of_lending_protocol = ctx.accounts.program_usdc_account.key();

    let number_of_lamports_to_be_sent_to_lending_protocol = amount_of_usdc_loan_required
        .checked_mul(5)
        .unwrap()
        .checked_mul(collateral_requirement_percentage as u64)
        .unwrap()
        .checked_div(100)
        .unwrap();

    let credora_wallet_sol_balance = ctx.accounts.credora_wallet.to_account_info().lamports();
    require!(
        credora_wallet_sol_balance >= number_of_lamports_to_be_sent_to_lending_protocol,
        ErrorCode::InsufficientSolBalance
    );

    let credora_wallet = &mut ctx.accounts.credora_wallet;
    credora_wallet.total_ongoing_collateralised_loan = credora_wallet
        .total_ongoing_collateralised_loan
        .checked_add(amount_of_usdc_loan_required)
        .unwrap();
    credora_wallet.total_number_of_transactions += 1;
    credora_wallet.total_number_of_collateralised_loans += 1;

    update_credit_score(credora_wallet)?;
    update_limits(credora_wallet)?;
    update_interest_rate_on_uncollateralised_loan(credora_wallet)?;

    **ctx.accounts.credora_wallet.to_account_info().try_borrow_mut_lamports()? -= number_of_lamports_to_be_sent_to_lending_protocol;
    **ctx.accounts.protocol_state.to_account_info().try_borrow_mut_lamports()? += number_of_lamports_to_be_sent_to_lending_protocol;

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
                let mut data = vec![0x9a, 0x4c, 0x8d, 0x4e, 0x3f, 0x5b, 0x6c, 0x7d];
                data.extend_from_slice(&number_of_lamports_to_be_sent_to_lending_protocol.to_le_bytes());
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