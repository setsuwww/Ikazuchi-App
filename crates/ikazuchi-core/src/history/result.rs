use chrono::{Local, Timelike};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryBefore {
    pub nama_file: String,
    pub lokasi_file: String,
    pub extensi: String,
    pub ukuran_file: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryAfter {
    pub nama: String,
    pub lokasi: String,
    pub ukuran: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryTime {
    pub timestamp_ms: i64,
    pub tanggal: String, // "2025-05-12"
    pub waktu: String,   // "14:35:08" (Jam:Menit:Detik)
    pub jam: u32,
    pub menit: u32,
    pub detik: u32,
}

impl HistoryTime {
    pub fn now() -> Self {
        let now = Local::now();
        Self {
            timestamp_ms: now.timestamp_millis(),
            tanggal: now.format("%Y-%m-%d").to_string(),
            waktu: now.format("%H:%M:%S").to_string(),
            jam: now.hour(),
            menit: now.minute(),
            detik: now.second(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryEntry {
    pub id: String,
    pub operation: String, // contoh: "optimize" atau "simplify"
    pub before: HistoryBefore,
    pub after: HistoryAfter,
    pub saved_bytes: i64,
    pub saved_percentage: f64,
    pub waktu: HistoryTime,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AddHistoryPayload {
    pub operation: String,
    pub before: HistoryBefore,
    pub after: HistoryAfter,
}
