//! SigmaOS printer manager.

#![forbid(unsafe_code)]

use std::collections::BTreeMap;
use std::fmt;

#[derive(Debug)]
pub enum PrinterError {
    InvalidPrinter(String),
}

impl fmt::Display for PrinterError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidPrinter(e) => write!(f, "invalid printer: {e}"),
        }
    }
}

impl std::error::Error for PrinterError {}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct Printer {
    pub id: String,
    pub name: String,
    pub uri: String,
    pub default: bool,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PrinterConfig {
    pub default_printer: String,
    pub printers: BTreeMap<String, Printer>,
}

impl PrinterConfig {
    pub fn new() -> Self {
        Self {
            default_printer: String::new(),
            printers: BTreeMap::new(),
        }
    }

    pub fn add_printer(&mut self, printer: Printer) -> Result<(), PrinterError> {
        if printer.name.is_empty() || printer.uri.is_empty() {
            return Err(PrinterError::InvalidPrinter("name or uri empty".into()));
        }
        self.printers.insert(printer.id.clone(), printer);
        Ok(())
    }

    pub fn list_printers(&self) -> Vec<&Printer> {
        self.printers.values().collect()
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(s: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(s)
    }
}

impl Default for PrinterConfig {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add_printer() {
        let mut cfg = PrinterConfig::new();
        let printer = Printer {
            id: "1".to_string(),
            name: "HP LaserJet".to_string(),
            uri: "ipp://192.168.1.100".to_string(),
            default: true,
        };
        assert!(cfg.add_printer(printer.clone()).is_ok());
        assert_eq!(cfg.list_printers().len(), 1);
    }

    #[test]
    fn test_json_roundtrip() {
        let mut cfg = PrinterConfig::new();
        cfg.add_printer(Printer {
            id: "1".to_string(),
            name: "HP".to_string(),
            uri: "ipp://localhost".to_string(),
            default: false,
        })
        .unwrap();
        let json = cfg.to_json().unwrap();
        let cfg2 = PrinterConfig::from_json(&json).unwrap();
        assert_eq!(cfg2.printers.len(), 1);
    }
}
