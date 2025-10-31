use crate::state::CredoraWallet;
use anchor_lang::prelude::*;

pub fn update_interest_rate_on_uncollateralised_loan(credora_wallet: &mut CredoraWallet) -> Result<()> {
    if credora_wallet.is_defaulter {
        return Ok(());
    }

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

    credora_wallet.interest_rate_on_uncollateralised_loan = (1000_u128)
        .checked_add(
            (2000_u128)
                .checked_mul((1000 - credora_wallet.credit_score) as u128)
                .unwrap()
                .checked_div(500)
                .unwrap(),
        )
        .unwrap()
        .checked_add(
            (500_u128)
                .checked_mul(std::cmp::min(debt_ratio as u128, 1000) as u128)
                .unwrap()
                .checked_div(1000)
                .unwrap(),
        )
        .unwrap() as u64;

    Ok(())
}