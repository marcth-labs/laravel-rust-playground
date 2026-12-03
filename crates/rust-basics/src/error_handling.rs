//! `Option<T>`, `Result<T, E>`, and the `?` operator.
//!
//! Rust has no `null` and no `try/catch` exceptions:
//! - Missing values use `Option<T>` (`Some(val)` or `None`).
//! - Fallible operations use `Result<T, E>` (`Ok(val)` or `Err(e)`).
//! - `?` unwraps `Ok`/`Some` or returns `Err`/`None` early to the caller.

#[derive(Debug, PartialEq, Eq)]
pub enum ParseIdError {
    Empty,
    InvalidNumber,
    MustBePositive,
}

/// Parses a route parameter like `"42"` into a positive `u64` ID.
pub fn parse_positive_id(raw: &str) -> Result<u64, ParseIdError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(ParseIdError::Empty);
    }

    let id: u64 = trimmed.parse().map_err(|_| ParseIdError::InvalidNumber)?;

    if id == 0 {
        return Err(ParseIdError::MustBePositive);
    }

    Ok(id)
}

/// Chains multiple fallible steps cleanly with `?` (similar to a Laravel FormRequest + lookup).
pub fn load_record_label(raw_id: &str, records: &[(u64, &str)]) -> Result<String, ParseIdError> {
    let id = parse_positive_id(raw_id)?;

    let label = records
        .iter()
        .find(|(record_id, _)| *record_id == id)
        .map(|(_, name)| (*name).to_string())
        .unwrap_or_else(|| format!("Unknown #{id}"));

    Ok(label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_route_ids_with_result() {
        assert_eq!(parse_positive_id("42"), Ok(42));
        assert_eq!(parse_positive_id(""), Err(ParseIdError::Empty));
        assert_eq!(parse_positive_id("abc"), Err(ParseIdError::InvalidNumber));
        assert_eq!(parse_positive_id("0"), Err(ParseIdError::MustBePositive));
    }

    #[test]
    fn propagates_errors_with_question_mark_operator() {
        let db = [(1, "First Post"), (2, "Second Post")];

        assert_eq!(load_record_label("2", &db), Ok(String::from("Second Post")));
        assert_eq!(
            load_record_label("99", &db),
            Ok(String::from("Unknown #99"))
        );
        assert_eq!(
            load_record_label("bad", &db),
            Err(ParseIdError::InvalidNumber)
        );
    }
}
