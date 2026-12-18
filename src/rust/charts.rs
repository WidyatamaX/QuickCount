use crate::finance::{local_day_start_ms, signed_amount, sort_transactions_chronologically};
use crate::format::{civil_from_days, days_from_civil, format_date_short};
use crate::types::{AreaPoint, CandleTimeframe, OhlcCandle, PeriodFilter, Transaction};

const DAY_MS: i64 = 86_400_000;
const WIB_OFFSET_MS: i64 = 7 * 3_600_000;

fn to_chart_utc_day_sec(ms: i64) -> i64 {
    let local_days = (ms + WIB_OFFSET_MS).div_euclid(DAY_MS);
    local_days * 86_400
}

pub fn build_balance_area_series(
    transactions: &[Transaction],
    filter: PeriodFilter,
    now_ms: i64,
) -> Vec<AreaPoint> {
    let sorted = sort_transactions_chronologically(transactions);
    let today = local_day_start_ms(now_ms);
    let mut start = today
        - match filter {
            PeriodFilter::Days30 => 29,
            _ => 6,
        } * DAY_MS;

    if filter == PeriodFilter::All && !sorted.is_empty() {
        let first_day = local_day_start_ms(sorted[0].timestamp);
        start = first_day.min(today - 6 * DAY_MS);
    }

    let mut balance = 0_i64;
    let mut index = 0_usize;
    while index < sorted.len() && sorted[index].timestamp < start {
        balance += signed_amount(sorted[index]);
        index += 1;
    }

    let mut points = Vec::new();
    let mut ms = start;
    while ms <= today {
        let end = ms + DAY_MS - 1;
        while index < sorted.len() && sorted[index].timestamp <= end {
            balance += signed_amount(sorted[index]);
            index += 1;
        }
        points.push(AreaPoint {
            time_sec: to_chart_utc_day_sec(ms),
            value: balance,
            label_date: format_date_short(ms + WIB_OFFSET_MS),
        });
        ms += DAY_MS;
    }
    points
}

struct Bucket {
    start: i64,
    end: i64,
}

fn buckets_for(sorted: &[&Transaction], timeframe: CandleTimeframe, now_ms: i64) -> Vec<Bucket> {
    let first = sorted.first().map(|t| t.timestamp).unwrap_or(now_ms);
    let mut out = Vec::new();
    match timeframe {
        CandleTimeframe::Day1 => {
            let last = local_day_start_ms(now_ms);
            let mut cur = local_day_start_ms(first).min(last - 29 * DAY_MS);
            while cur <= last {
                out.push(Bucket {
                    start: cur,
                    end: cur + DAY_MS - 1,
                });
                cur += DAY_MS;
            }
        }
        CandleTimeframe::Week1 => {
            let monday_ms = |ms: i64| {
                let local_days = (ms + WIB_OFFSET_MS).div_euclid(DAY_MS);
                // 1970-01-01 was Thursday (index 3 if Mon=0)
                let weekday = (local_days + 3).rem_euclid(7);
                (local_days - weekday) * DAY_MS - WIB_OFFSET_MS
            };
            let last = monday_ms(now_ms);
            let mut cur = monday_ms(first).min(last - 11 * 7 * DAY_MS);
            while cur <= last {
                out.push(Bucket {
                    start: cur,
                    end: cur + 7 * DAY_MS - 1,
                });
                cur += 7 * DAY_MS;
            }
        }
        CandleTimeframe::Month1 => {
            let ym = |ms: i64| {
                let (y, m, _) = civil_from_days((ms + WIB_OFFSET_MS).div_euclid(DAY_MS));
                y * 12 + i64::from(m - 1)
            };
            let last = ym(now_ms);
            let start = ym(first).min(last - 11);
            for m_idx in start..=last {
                let y = m_idx.div_euclid(12);
                let mo = (m_idx.rem_euclid(12) + 1) as u32;
                let ny = (m_idx + 1).div_euclid(12);
                let nmo = ((m_idx + 1).rem_euclid(12) + 1) as u32;
                let b_start = days_from_civil(y, mo, 1) * DAY_MS - WIB_OFFSET_MS;
                let b_end = days_from_civil(ny, nmo, 1) * DAY_MS - WIB_OFFSET_MS - 1;
                out.push(Bucket {
                    start: b_start,
                    end: b_end,
                });
            }
        }
    }
    out
}

pub fn build_ohlc_candles(
    transactions: &[Transaction],
    timeframe: CandleTimeframe,
    now_ms: i64,
) -> Vec<OhlcCandle> {
    let sorted = sort_transactions_chronologically(transactions);
    let buckets = buckets_for(&sorted, timeframe, now_ms);
    let first_start = buckets.first().map(|b| b.start).unwrap_or(now_ms);

    let mut index = 0_usize;
    let mut balance = 0_i64;
    while index < sorted.len() && sorted[index].timestamp < first_start {
        balance += signed_amount(sorted[index]);
        index += 1;
    }

    buckets
        .into_iter()
        .map(|bucket| {
            let open = balance;
            let mut high = open;
            let mut low = open;
            let mut close = open;
            let mut tx_count = 0_usize;
            let mut volume = 0_i64;

            while index < sorted.len() && sorted[index].timestamp <= bucket.end {
                let tx = sorted[index];
                index += 1;
                if tx.timestamp < bucket.start {
                    continue;
                }
                balance += signed_amount(tx);
                high = high.max(balance);
                low = low.min(balance);
                close = balance;
                tx_count += 1;
                volume += tx.amount;
            }

            OhlcCandle {
                time_sec: to_chart_utc_day_sec(bucket.start),
                open,
                high,
                low,
                close,
                tx_count,
                volume,
            }
        })
        .collect()
}

pub fn compute_moving_average(candles: &[OhlcCandle], period: usize) -> Vec<Option<f64>> {
    if period == 0 || candles.is_empty() {
        return vec![None; candles.len()];
    }
    let mut out = Vec::with_capacity(candles.len());
    let mut running_sum = 0_i128;
    for (i, c) in candles.iter().enumerate() {
        running_sum += i128::from(c.close);
        if i >= period {
            running_sum -= i128::from(candles[i - period].close);
        }
        if i + 1 >= period {
            out.push(Some(running_sum as f64 / period as f64));
        } else {
            out.push(None);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_series_and_candles_match_spec() {
        let now = days_from_civil(2026, 11, 24) * 86_400_000 + 12 * 3_600_000;
        let area = build_balance_area_series(&[], PeriodFilter::Days7, now);
        assert_eq!(area.len(), 7);
        assert!(area.iter().all(|p| p.value == 0));

        let candles = build_ohlc_candles(&[], CandleTimeframe::Day1, now);
        assert_eq!(candles.len(), 30);
        assert!(candles
            .iter()
            .all(|c| c.open == 0 && c.high == 0 && c.low == 0 && c.close == 0));
    }
}
