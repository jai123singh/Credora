use crate::state::CredoraWallet;
use anchor_lang::prelude::*;

pub fn update_limits(credora_wallet: &mut CredoraWallet) -> Result<()> {
    if credora_wallet.is_defaulter {
        return Ok(());
    }

    let estimated_gas_fees_paid = credora_wallet
        .total_number_of_transactions
        .checked_mul(500)
        .unwrap();

    let last_uncollateralised_loan_max_limit = credora_wallet.uncollateralised_loan_max_limit;

    let debt_ratio = credora_wallet
        .total_uncollateralised_loan_taken_till_now
        .checked_add(credora_wallet.total_ongoing_uncollateralised_loan)
        .unwrap()
        .checked_add(1)
        .unwrap()
        .checked_mul(1000)
        .unwrap()
        .checked_div(
            credora_wallet
                .total_collateralised_loan_taken_till_now
                .checked_add(credora_wallet.total_ongoing_collateralised_loan)
                .unwrap()
                .checked_add(2)
                .unwrap(),
        )
        .unwrap();

    if credora_wallet.total_number_of_uncollateralised_loans == 0 {
        credora_wallet.uncollateralised_loan_max_limit = credora_wallet
            .total_interest_paid_on_collateralised_loan_till_now
            .checked_div(2)
            .unwrap()
            .checked_add(estimated_gas_fees_paid.checked_mul(5).unwrap())
            .unwrap()
            .checked_add(50_000_000)
            .unwrap();
    } else {
        let k_numerator = (5_u128)
            .checked_mul(std::cmp::max(
                (1_000_000_000_u128)
                    .checked_sub(last_uncollateralised_loan_max_limit as u128)
                    .unwrap_or(0),
                0,
            ) as u128)
            .unwrap()
            .checked_add(500_000_000)
            .unwrap();
        let k = k_numerator.checked_div(1_000_000).unwrap();

        let base_uncollateralised_loan_max_limit = (last_uncollateralised_loan_max_limit as u128)
            .checked_add(
                (k as u128)
                    .checked_mul(credora_wallet.last_interest_paid_on_uncollateralised_loan as u128)
                    .unwrap()
                    .checked_div(1000)
                    .unwrap(),
            )
            .unwrap();

        let caution_factor = (1000_u128)
            .checked_sub(std::cmp::min(
                (debt_ratio as u128).checked_mul(200).unwrap().checked_div(1000).unwrap(),
                200,
            ) as u128)
            .unwrap();

        credora_wallet.uncollateralised_loan_max_limit = base_uncollateralised_loan_max_limit
            .checked_mul(caution_factor)
            .unwrap()
            .checked_div(1000)
            .unwrap() as u64;
    }

    credora_wallet.uncollateralised_loan_max_limit = std::cmp::max(
        credora_wallet.uncollateralised_loan_max_limit,
        credora_wallet.total_ongoing_uncollateralised_loan,
    );

    credora_wallet.remaining_uncollateralised_loan_limit = credora_wallet
        .uncollateralised_loan_max_limit
        .checked_sub(credora_wallet.total_ongoing_uncollateralised_loan)
        .unwrap();

    Ok(())
}