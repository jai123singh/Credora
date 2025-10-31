use crate::{error::ErrorCode, state::*};
use anchor_lang::prelude::*;

#[derive(Accounts)]
pub struct Initialise<'info> {
    #[account(mut)]
    pub payer: Signer<'info>,
    #[account(
        init,
        payer = payer,
        space = 8 + 32 + 1,
        seeds = [b"state"],
        bump,
        constraint = !state.is_initialized @ ErrorCode::AlreadyInitialized
    )]
    pub state: Account<'info, State>,
    #[account(
        init,
        payer = payer,
        space = 8 + 4 + (32 * 100),
        seeds = [b"defaulter_list"],
        bump
    )]
    pub defaulter_list: Account<'info, DefaulterList>,
    #[account(
        init,
        payer = payer,
        space = 8 + 4 + (32 * 100),
        seeds = [b"whitelist_protocols"],
        bump
    )]
    pub whitelist_protocols: Account<'info, WhitelistProtocols>,
    pub system_program: Program<'info, System>,
}

pub fn handler(
    ctx: Context<Initialise>,
    pub_key: Pubkey,
    demo_lending_protocol: Pubkey,
) -> Result<()> {
    let state = &mut ctx.accounts.state;
    let defaulter_list = &mut ctx.accounts.defaulter_list;
    let whitelist_protocols = &mut ctx.accounts.whitelist_protocols;

    state.public_key_of_the_backend = pub_key;
    state.is_initialized = true;
    defaulter_list.defaulters = Vec::new();
    whitelist_protocols.protocols = Vec::new();
    whitelist_protocols.protocols.push(demo_lending_protocol);

    Ok(())
}