use std::collections::HashMap;
use std::sync::OnceLock;

use serde::Deserialize;
use thiserror::Error;

const BUNDLED_PRICES: &str = include_str!("../prices.toml");
const PER_MILLION: f64 = 1_000_000.0;

/// USD per 1M tokens. Cache fields optional — A7 fills them from `input`.
#[derive(Debug, Clone, Deserialize)]
pub struct ModelPrice {
    pub input: f64,
    pub output: f64,
    pub cache_read: Option<f64>,
    pub cache_write: Option<f64>,
}

impl ModelPrice {
    pub fn cache_read(&self) -> f64 {
        self.cache_read.unwrap_or(self.input * 0.1)
    }

    pub fn cache_write(&self) -> f64 {
        self.cache_write.unwrap_or(self.input * 1.25)
    }
}

#[derive(Debug, Error)]
pub enum PricingError {
    #[error("unknown model: {0}")]
    UnknownModel(String),
    #[error("prices.toml: {0}")]
    Parse(String),
}

#[derive(Debug, Clone)]
pub struct PriceTable {
    models: HashMap<String, ModelPrice>,
}

impl PriceTable {
    pub fn parse(toml_src: &str) -> Result<Self, PricingError> {
        let models: HashMap<String, ModelPrice> =
            toml::from_str(toml_src).map_err(|e| PricingError::Parse(e.to_string()))?;
        Ok(Self { models })
    }

    pub fn bundled() -> &'static Self {
        static TABLE: OnceLock<PriceTable> = OnceLock::new();
        TABLE.get_or_init(|| Self::parse(BUNDLED_PRICES).expect("bundled prices.toml"))
    }

    pub fn insert(&mut self, id: impl Into<String>, price: ModelPrice) {
        self.models.insert(id.into(), price);
    }

    /// Exact id, then longest table key that is a prefix of `model`,
    /// then a family substring (opus / sonnet / terra / …).
    pub fn resolve(&self, model: &str) -> Option<&ModelPrice> {
        if let Some(price) = self.models.get(model) {
            return Some(price);
        }
        if let Some(price) = self
            .models
            .iter()
            .filter(|(key, _)| model.starts_with(key.as_str()))
            .max_by_key(|(key, _)| key.len())
            .map(|(_, price)| price)
        {
            return Some(price);
        }
        family_key(model).and_then(|key| self.models.get(key))
    }

    pub fn cost(
        &self,
        model: &str,
        input: u64,
        output: u64,
        cache_read: u64,
        cache_write: u64,
    ) -> Result<f64, PricingError> {
        let p = self
            .resolve(model)
            .ok_or_else(|| PricingError::UnknownModel(model.to_string()))?;
        Ok(api_usd(
            input,
            output,
            cache_read,
            cache_write,
            p.input,
            p.output,
            p.cache_read(),
            p.cache_write(),
        ))
    }
}

/// `(in*pin + out*pout + cr*pcr + cw*pcw) / 1e6`
pub fn api_usd(
    input: u64,
    output: u64,
    cache_read: u64,
    cache_write: u64,
    pin: f64,
    pout: f64,
    pcr: f64,
    pcw: f64,
) -> f64 {
    (input as f64 * pin + output as f64 * pout + cache_read as f64 * pcr + cache_write as f64 * pcw)
        / PER_MILLION
}

fn family_key(model: &str) -> Option<&'static str> {
    let m = model.to_ascii_lowercase();
    if m.contains("fable") || m.contains("opus") {
        return Some("claude-opus-4-6");
    }
    if m.contains("sonnet") || m.contains("haiku") {
        return Some("claude-sonnet-4-6");
    }
    if m.contains("terra") || m.contains("gpt-5.5") {
        return Some("gpt-5.6-terra");
    }
    if m.contains("luna") {
        return Some("gpt-5.6-luna");
    }
    if m.contains("sol") {
        return Some("gpt-5.6-sol");
    }
    if m.contains("grok") {
        return Some("grok-4.6");
    }
    if m.contains("deepseek") || m.contains("kimi") || m.contains("qwen") {
        return Some("mystery");
    }
    None
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PriceOrigin {
    Table,
    Missing,
}

impl PriceOrigin {
    pub fn label(self) -> &'static str {
        match self {
            PriceOrigin::Table => "가격표",
            PriceOrigin::Missing => "단가없음",
        }
    }
}

pub fn cost_tagged(
    model: &str,
    input: u64,
    output: u64,
    cache_read: u64,
    cache_write: u64,
) -> (f64, PriceOrigin) {
    match cost(model, input, output, cache_read, cache_write) {
        Ok(usd) => (usd, PriceOrigin::Table),
        Err(_) => (0.0, PriceOrigin::Missing),
    }
}

/// Unknown model → $0 so live scans still show tokens.
pub fn cost_lenient(
    model: &str,
    input: u64,
    output: u64,
    cache_read: u64,
    cache_write: u64,
) -> f64 {
    cost(model, input, output, cache_read, cache_write).unwrap_or(0.0)
}

/// `pricing::cost` — bundled table, no reasoning argument (A5), no tiers (A8).
pub fn cost(
    model: &str,
    input: u64,
    output: u64,
    cache_read: u64,
    cache_write: u64,
) -> Result<f64, PricingError> {
    PriceTable::bundled().cost(model, input, output, cache_read, cache_write)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EPS: f64 = 1e-9;

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < EPS,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn known_model_fixed_usd() {
        // 1M in + 1M out of opus @ 15 / 75 → $90
        let usd = cost("claude-opus-4-6", 1_000_000, 1_000_000, 0, 0).unwrap();
        assert_close(usd, 90.0);
    }

    #[test]
    fn family_substring_maps_opus_4_8() {
        let usd = cost("claude-opus-4-8", 1_000_000, 0, 0, 0).unwrap();
        assert_close(usd, 15.0);
        let usd = cost("claude-fable-5", 1_000_000, 0, 0, 0).unwrap();
        assert_close(usd, 15.0);
    }

    #[test]
    fn prefix_match_uses_family_row() {
        let usd = cost("claude-opus-4-6-20260801", 1_000_000, 0, 0, 0).unwrap();
        assert_close(usd, 15.0);
    }

    #[test]
    fn unknown_model_cache_defaults() {
        // [mystery] has only input/output; A7 → read=0.1, write=1.25
        let usd = cost("mystery", 1_000_000, 0, 1_000_000, 1_000_000).unwrap();
        assert_close(usd, 1.0 + 0.1 + 1.25);
    }

    #[test]
    fn missing_cache_on_custom_row() {
        let mut table = PriceTable {
            models: HashMap::new(),
        };
        table.insert(
            "custom-v1",
            ModelPrice {
                input: 2.0,
                output: 8.0,
                cache_read: None,
                cache_write: None,
            },
        );
        let usd = table
            .cost("custom-v1", 1_000_000, 0, 1_000_000, 1_000_000)
            .unwrap();
        assert_close(usd, 2.0 + 0.2 + 2.5);
    }

    #[test]
    fn unknown_id_errors() {
        assert!(matches!(
            cost("no-such-model", 1, 0, 0, 0),
            Err(PricingError::UnknownModel(_))
        ));
    }
}
