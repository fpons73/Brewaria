//! SQLite repositories. Every function takes a connection (or transaction) so callers decide
//! the transaction boundary (RNF-08).

pub mod beers;
pub mod breweries;
pub mod countries;
pub mod country_codes;
pub mod gallery;
pub mod items;
pub mod settings;
pub mod stats;

/// Trims a text value and turns blank strings into `None`.
pub(crate) fn clean(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::clean;

    #[test]
    fn clean_trims_and_drops_blank_values() {
        assert_eq!(clean(Some("  Lervig  ")), Some("Lervig".into()));
        assert_eq!(clean(Some("   ")), None);
        assert_eq!(clean(None), None);
    }
}
