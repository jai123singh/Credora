use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token::{self, Token, TokenAccount};
use crate::state::*;
use crate::errors::*;
use crate::constants::*;

pub fn initialize(ctx: Context<Initialize>, credora_program_address: Pubkey) -> Result<()> {
    let protocol_state = &mut ctx.accounts.protocol_state;

    require!(
        !protocol_state.is_initialized,
        LendingError::AlreadyInitialized
    );

    protocol_state.annual_interest_rate_on_collateralised_loan = 8;
    protocol_state.collateral_requirement_percentage = 200;
    protocol_state.program_usdc_account = ctx.accounts.program_usdc_account.key();
    protocol_state.credora_program_address = credora_program_address;
    protocol_state.is_initialized = true;
    protocol_state.bump = ctx.bumps.protocol_state;

    msg!("Lending protocol initialized successfully");
    msg!("Credora program address: {}", credora_program_address);
    msg!("Annual interest rate: 8%");
    msg!("Collateral requirement: 200%");
    msg!("Program USDC account: {}", ctx.accounts.program_usdc_account.key());

    Ok(())
}

#[derive(Accounts)]
pub struct Initialize<'info> {
    #[account(
        init,
        payer = authority,
        space = 8 + ProtocolState::INIT_SPACE,
        seeds = [b"protocol_state"],
        bump
    )]
    pub protocol_state: Account<'info, ProtocolState>,

    #[account(
        init,
        payer = authority,
        associated_token::mint = usdc_mint,
        associated_token::authority = protocol_state,
    )]
    pub program_usdc_account: Account<'info, TokenAccount>,

    pub usdc_mint: Account<'info, token::Mint>,

    #[account(mut)]
    pub authority: Signer<'info>,

    pub token_program: Program<'info, Token>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}
