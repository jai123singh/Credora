use anchor_lang::prelude::*;

pub mod constants;
pub mod error;
pub mod state;
pub mod context;
pub mod instructions;
pub mod utils;

use instructions::*;
use state::*;
use utils::*;

declare_id!("7Aafjt83JfsPvRXAZdBtDjwaoPAJtoUnr18Ug4QMzYH3");

#[program]
pub mod credora {
    use super::*;

    pub fn initialise(
        ctx: Context<Initialise>,
        pub_key: Pubkey,
        demo_lending_protocol: Pubkey,
    ) -> Result<()> {
        instructions::initialise::handler(ctx, pub_key, demo_lending_protocol)
    }

    pub fn create_credora_wallet_of_user(
        ctx: Context<CreateCredoraWallet>,
        sha256_hash: [u8; 32],
    ) -> Result<()> {
        instructions::create_credora_wallet::handler(ctx, sha256_hash)
    }

    pub fn send_sol(ctx: Context<SendSol>, number_of_lamports: u64) -> Result<()> {
        instructions::send_sol::handler(ctx, number_of_lamports)
    }

    pub fn send_usdc(ctx: Context<SendUsdc>, usdc_amt_to_be_sent: u64) -> Result<()> {
        instructions::send_usdc::handler(ctx, usdc_amt_to_be_sent)
    }

    pub fn take_collateralised_loan(
        ctx: Context<TakeCollateralisedLoan>,
        amount_of_usdc_loan_required: u64,
    ) -> Result<()> {
        instructions::take_collateralised_loan::handler(ctx, amount_of_usdc_loan_required)
    }

    pub fn repay_collateralised_loan(
        ctx: Context<RepayCollateralisedLoan>,
        count: u64,
    ) -> Result<()> {
        instructions::repay_collateralised_loan::handler(ctx, count)
    }

    pub fn take_uncollateralised_loan(
        ctx: Context<TakeUncollateralisedLoan>,
        amount_of_usdc_loan_required: u64,
        amount_of_time_within_which_the_loan_will_be_payed_back: i64,
    ) -> Result<()> {
        instructions::take_uncollateralised_loan::handler(
            ctx,
            amount_of_usdc_loan_required,
            amount_of_time_within_which_the_loan_will_be_payed_back,
        )
    }

    pub fn repay_uncollateralised_loan(
        ctx: Context<RepayUncollateralisedLoan>,
        count: u64,
    ) -> Result<()> {
        instructions::repay_uncollateralised_loan::handler(ctx, count)
    }

    pub fn check_and_mark_uncollateralised_loan_defaulter(
        ctx: Context<CheckAndMarkUncollateralisedLoanDefaulter>,
        pub_key: Pubkey,
        count: u64,
    ) -> Result<()> {
        instructions::check_and_mark_uncollateralised_loan_defaulter::handler(ctx, pub_key, count)
    }
}