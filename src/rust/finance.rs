use std::cmp::Ordering;
use crate::types::{BalanceSummary, CalibrationMetadata, CashflowDirection, PeriodFilter, Transaction, TransactionType};

pub const MAX_IDR_AMOUNT: i64 = 999_999_999_999;

pub fn signed_amount(tx: &Transaction) -> i64 {
    match tx.direction {
        CashflowDirection::In => tx.amount,
        CashflowDirection::Out => -tx.amount,
    }
}

pub fn sort_transactions_chronologically(transactions: &[Transaction]) -> Vec<&Transaction> {
    let mut refs: Vec<&Transaction> = transactions.iter().collect();
    refs.sort_by(|a, b| {
        a.timestamp
            .cmp(&b.timestamp)
            .then_with(|| a.created_at.cmp(&b.created_at))
            .then_with(|| a.id.cmp(&b.id))
    });
    refs
}

pub fn sort_transactions_newest_first(transactions: &mut [Transaction]) {
    transactions.sort_by(|a, b| {
        b.timestamp
            .cmp(&a.timestamp)
            .then_with(|| b.created_at.cmp(&a.created_at))
            .then_with(|| match a.id.cmp(&b.id) {
                Ordering::Less => Ordering::Greater,
                Ordering::Greater => Ordering::Less,
                Ordering::Equal => Ordering::Equal,
            })
    });
}

const DAY_MS: i64 = 86_400_000;
const WIB_OFFSET_MS: i64 = 7 * 3_600_000;

pub fn local_day_start_ms(ms: i64) -> i64 {
    let shifted = ms + WIB_OFFSET_MS;
    let floored = shifted - shifted.rem_euclid(DAY_MS);
    floored - WIB_OFFSET_MS
}

pub fn period_bounds(filter: PeriodFilter, now_ms: i64) -> (i64, i64) {
    let start_today = local_day_start_ms(now_ms);
    let end_today = start_today + DAY_MS - 1;
    let days = match filter {
        PeriodFilter::Today => Some(0),
        PeriodFilter::Days7 => Some(6),
        PeriodFilter::Days30 => Some(29),
        PeriodFilter::All => None,
    };
    let start_ms = match days {
        Some(d) => start_today - d * DAY_MS,
        None => 0,
    };
    (start_ms, end_today)
}

pub fn calculate_balance_summary(
    transactions: &[Transaction],
    filter: PeriodFilter,
    include_calibration_in_stats: bool,
    now_ms: i64,
) -> BalanceSummary {
    let (start_ms, end_ms) = period_bounds(filter, now_ms);
    let mut current_balance = 0_i64;
    let mut opening_balance = 0_i64;
    let mut period_income = 0_i64;
    let mut period_expense = 0_i64;
    let mut period_calibration_net = 0_i64;

    for tx in transactions {
        let signed = signed_amount(tx);
        current_balance += signed;
        if tx.timestamp < start_ms {
            opening_balance += signed;
        }
        if tx.timestamp >= start_ms && tx.timestamp <= end_ms {
            match tx.tx_type {
                TransactionType::Income => period_income += tx.amount,
                TransactionType::Expense => period_expense += tx.amount,
                TransactionType::Calibration => {
                    period_calibration_net += signed;
                    if include_calibration_in_stats {
                        match tx.direction {
                            CashflowDirection::In => period_income += tx.amount,
                            CashflowDirection::Out => period_expense += tx.amount,
                        }
                    }
                }
            }
        }
    }

    let equity_change = current_balance - opening_balance;
    let pnl = if opening_balance > 0 {
        (equity_change as f64 / opening_balance as f64) * 100.0
    } else if current_balance > 0 {
        100.0
    } else if current_balance < 0 {
        -100.0
    } else {
        0.0
    };

    BalanceSummary {
        current_balance,
        opening_balance,
        period_income,
        period_expense,
        period_net: period_income - period_expense,
        period_pnl_percent: (pnl * 100.0).round() / 100.0,
        period_calibration_net,
    }
}

pub fn create_calibration_transaction(
    actual_balance: i64,
    current_recorded_balance: i64,
    now_ms: i64,
) -> Result<Option<Transaction>, String> {
    if !(0..=MAX_IDR_AMOUNT).contains(&actual_balance) {
        return Err("Saldo harus berupa bilangan bulat Rupiah yang valid (0..999M).".to_owned());
    }
    let delta = actual_balance - current_recorded_balance;
    if delta == 0 {
        return Ok(None);
    }
    let direction = if delta > 0 {
        CashflowDirection::In
    } else {
        CashflowDirection::Out
    };
    Ok(Some(Transaction {
        id: format!("tx_{now_ms}_cal"),
        tx_type: TransactionType::Calibration,
        direction,
        amount: delta.abs(),
        category_id: "cat_calibration".to_owned(),
        note: "Kalibrasi".to_owned(),
        timestamp: now_ms,
        created_at: now_ms,
        metadata: Some(CalibrationMetadata {
            previous_balance: current_recorded_balance,
            actual_balance,
            delta,
        }),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::format::days_from_civil;

    fn sample_tx(
        id: &str,
        tx_type: TransactionType,
        direction: CashflowDirection,
        amount: i64,
        timestamp: i64,
    ) -> Transaction {
        Transaction {
            id: id.to_owned(),
            tx_type,
            direction,
            amount,
            category_id: "cat_test".to_owned(),
            note: String::new(),
            timestamp,
            created_at: timestamp,
            metadata: None,
        }
    }

    #[test]
    fn calibration_and_balance_match_ts_spec() {
        let now = days_from_civil(2026, 11, 24) * 86_400_000 + 12 * 3_600_000;
        let income = sample_tx("income", TransactionType::Income, CashflowDirection::In, 500_000, now);
        let calibration = create_calibration_transaction(350_000, 500_000, now + 1)
            .expect("valid")
            .expect("non-zero delta");
        let summary = calculate_balance_summary(&[income, calibration], PeriodFilter::Days30, false, now + 2);
        assert_eq!(summary.current_balance, 350_000);
        assert_eq!(summary.period_income, 500_000);
        assert_eq!(summary.period_expense, 0);
        assert_eq!(create_calibration_transaction(0, 0, now).unwrap(), None);
    }

    #[test]
    fn calibration_from_negative_to_positive_balance() {
        let now = 1_700_000_000_000;
        let cal = create_calibration_transaction(100_000, -50_000, now).unwrap().unwrap();
        assert_eq!(cal.direction, CashflowDirection::In);
        assert_eq!(cal.amount, 150_000);
    }
}
