use anchor_lang::prelude::*;

pub mod instructions;
pub mod state;
pub mod errors;
pub mod constants;

use instructions::*;

declare_id!("BVcbjhBfFcAzc6xzjx7SxETWa1QK8NVZ6sar5YkXBusF");

#[program]
pub mod demo_lending_protocol {
    use super::*;

    pub fn initialize(ctx: Context<Initialize>, credora_program_address: Pubkey) -> Result<()> {
        instructions::initialize::initialize(ctx, credora_program_address)
    }

    pub fn get_collateralised_loan(
        ctx: Context<GetCollateralisedLoan>,
        amount_of_sol_deposited: u64,
    ) -> Result<()> {
        instructions::get_collateralised_loan::get_collateralised_loan(ctx, amount_of_sol_deposited)
    }

    pub fn get_uncollateralised_loan(
        ctx: Context<GetUncollateralisedLoan>,
        amount_of_usdc_wanted: u64,
    ) -> Result<()> {
        instructions::get_uncollateralised_loan::get_uncollateralised_loan(
            ctx,
            amount_of_usdc_wanted,
        )
    }

    pub fn repay_collateral_loan(
        ctx: Context<RepayCollateralLoan>,
        sol_to_be_returned: u64,
    ) -> Result<()> {
        instructions::repay_collateral_loan::repay_collateral_loan(ctx, sol_to_be_returned)
    }
}
