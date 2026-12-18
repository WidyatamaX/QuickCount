use crate::format::{format_iso_utc, now_unix_ms};
use crate::types::{AppSettings, BackupPayload, Category, Transaction};

pub fn parse_and_validate_backup_json(text: &str) -> Result<BackupPayload, String> {
    let payload: BackupPayload =
        serde_json::from_str(text).map_err(|e| format!("Format JSON backup tidak valid: {e}"))?;

    if payload.app != "defisit-harian" || payload.version != 1 {
        return Err("File ini bukan backup Defisit Harian versi 1.".to_owned());
    }
    if payload.settings.id != "app_settings" {
        return Err("Pengaturan backup tidak valid.".to_owned());
    }
    for tx in &payload.transactions {
        if tx.id.is_empty() || tx.amount <= 0 || tx.category_id.is_empty() {
            return Err(format!("Transaksi '{}' tidak valid.", tx.id));
        }
    }
    for cat in &payload.categories {
        if cat.id.is_empty() || cat.name.is_empty() || cat.icon_name.is_empty() {
            return Err("Kategori backup tidak valid.".to_owned());
        }
    }
    Ok(payload)
}

pub fn make_backup_payload(
    settings: AppSettings,
    categories: Vec<Category>,
    transactions: Vec<Transaction>,
) -> BackupPayload {
    BackupPayload {
        app: "defisit-harian".to_owned(),
        version: 1,
        exported_at: format_iso_utc(now_unix_ms()),
        settings,
        categories,
        transactions,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::{default_categories, CashflowDirection, TransactionType};

    #[test]
    fn rejects_corrupt_json_and_roundtrips_valid() {
        assert!(parse_and_validate_backup_json("{broken").is_err());

        let payload = make_backup_payload(
            AppSettings::default(),
            default_categories(),
            vec![Transaction {
                id: "tx_1".to_owned(),
                tx_type: TransactionType::Income,
                direction: CashflowDirection::In,
                amount: 100_000,
                category_id: "cat_salary".to_owned(),
                note: "Gaji".to_owned(),
                timestamp: 1_700_000_000_000,
                created_at: 1_700_000_000_000,
                metadata: None,
            }],
        );
        let json = serde_json::to_string_pretty(&payload).unwrap();
        let parsed = parse_and_validate_backup_json(&json).unwrap();
        assert_eq!(parsed.transactions.len(), 1);
        assert_eq!(parsed.transactions[0].amount, 100_000);
    }
}
