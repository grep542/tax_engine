use anyhow::Result;
use std::collections::HashMap;
use std::path::Path;

pub type RawRow = HashMap<String, String>;

pub struct CsvLoader;

impl CsvLoader {
    pub fn load(path: &Path) -> Result<Vec<RawRow>> {
        let mut reader = csv::ReaderBuilder::new()
            .has_headers(true)
            .trim(csv::Trim::All)
            .flexible(true)
            .from_path(path)?;

        let headers: Vec<String> = reader
            .headers()?
            .iter()
            .map(|h| h.trim().trim_start_matches('\u{feff}').to_lowercase())
            .collect();

        let mut rows = Vec::new();
        for result in reader.records() {
            let record = result?;
            let mut row: RawRow = HashMap::new();

            for (index, header) in headers.iter().enumerate() {
                let value = record.get(index).unwrap_or("").trim().to_string();
                row.insert(header.clone(), value);
            }

            if row.values().all(|value| value.is_empty()) {
                continue;
            }

            rows.push(row);
        }

        Ok(rows)
    }

    pub fn load_many(paths: &[&Path]) -> Result<Vec<RawRow>> {
        let mut all_rows = Vec::new();
        for path in paths {
            all_rows.extend(Self::load(path)?);
        }
        Ok(all_rows)
    }
}
