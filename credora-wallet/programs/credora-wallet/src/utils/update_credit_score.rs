use crate::state::CredoraWallet;
use anchor_lang::prelude::*;

pub fn update_credit_score(credora_wallet: &mut CredoraWallet) -> Result<()> {
    if credora_wallet.is_defaulter {
        return Ok(());
    }

    let clock = Clock::get()?;
    let total_interest_paid = credora_wallet
        .total_interest_paid_on_collateralised_loan_till_now
        .checked_add(credora_wallet.total_interest_paid_on_uncollateralised_loan_till_now)
        .unwrap();
    let total_loan_taken = credora_wallet
        .total_collateralised_loan_taken_till_now
        .checked_add(credora_wallet.total_uncollateralised_loan_taken_till_now)
        .unwrap();

    let two_percent_of_total_loan_taken = total_loan_taken.checked_mul(2).unwrap().checked_div(100).unwrap();
    let payment_reliability_numerator = total_interest_paid.checked_mul(1000).unwrap();
    let payment_reliability_denominator = two_percent_of_total_loan_taken.checked_add(1).unwrap();
    let payment_reliability_ratio = payment_reliability_numerator
        .checked_div(payment_reliability_denominator)
        .unwrap();
    let payment_reliability = std::cmp::min(payment_reliability_ratio, 1000);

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
        ).unwrap();

    let successful_loan_repayment_ratio = credora_wallet
        .successful_loan_repayment_count
        .checked_add(1)
        .unwrap()
        .checked_mul(1000)
        .unwrap()
        .checked_div(
            credora_wallet
                .successful_loan_repayment_count
                .checked_add(2)
                .unwrap(),
        ).unwrap();

    let debt_management = (1000_u128)
        .checked_mul((1000 - std::cmp::min(debt_ratio as u128, 1000)) as u128)
        .unwrap()
        .checked_mul(successful_loan_repayment_ratio as u128)
        .unwrap()
        .checked_div(1000000)
        .unwrap() as u64;

    let credora_wallet_age =
        (clock.unix_timestamp - credora_wallet.credora_wallet_creation_timestamp) as u64;
    let age_factor_numerator = credora_wallet_age.checked_mul(1000000000).unwrap();
    let age_factor_ratio = age_factor_numerator.checked_div(15552000).unwrap();
    let age_factor = std::cmp::min(age_factor_ratio, 1000000000)
        .checked_mul(1000)
        .unwrap()
        .checked_div(1000000000)
        .unwrap();

    let credora_wallet_age_in_months = credora_wallet_age.checked_div(2592000).unwrap();
    let months_for_calc = std::cmp::max(credora_wallet_age_in_months, 1);
    let average_cash_inflow = credora_wallet
        .cummulative_cash_inflow
        .checked_div(months_for_calc)
        .unwrap();
    let average_cash_outflow = credora_wallet
        .cummulative_cash_outflow
        .checked_div(months_for_calc)
        .unwrap();
    let average_cash_flow_ratio = average_cash_inflow
        .checked_mul(1000)
        .unwrap()
        .checked_div(average_cash_outflow.checked_add(1).unwrap())
        .unwrap();

    let average_number_of_transactions_per_month = credora_wallet
        .total_number_of_transactions
        .checked_mul(1000)
        .unwrap()
        .checked_div(months_for_calc)
        .unwrap();

    let activity_consistency = (1000_u128)
        .checked_mul(std::cmp::min(
            (average_cash_flow_ratio as u128)
                .checked_mul(
                    std::cmp::min(average_number_of_transactions_per_month as u128, 50000) as u128,
                ).unwrap()
                .checked_div(50)
                .unwrap(),
            1000000,
        ) as u128).unwrap()
        .checked_div(1000000)
        .unwrap() as u64;

    let balance_stability = (1000_u128)
        .checked_mul(std::cmp::min(
            credora_wallet.average_wallet_balance as u128 / 1000000,
            1000,
        ) as u128).unwrap()
        .checked_div(1000)
        .unwrap() as u64;

    credora_wallet.credit_score = (20_u128)
        .checked_mul(payment_reliability as u128)
        .unwrap()
        .checked_add((20_u128).checked_mul(debt_management as u128).unwrap())
        .unwrap()
        .checked_add((20_u128).checked_mul(age_factor as u128).unwrap())
        .unwrap()
        .checked_add((25_u128).checked_mul(activity_consistency as u128).unwrap())
        .unwrap()
        .checked_add((15_u128).checked_mul(balance_stability as u128).unwrap())
        .unwrap()
        .checked_div(100)
        .unwrap() as u64;

    Ok(())
}