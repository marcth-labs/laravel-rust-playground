//! Ownership, Borrowing, and String Slices (`&str` vs `String`).
//!
//! PHP passes objects by handle and copies strings on write automatically.
//! Rust tracks a single owner for every heap value and lets you borrow
//! immutably (`&T`) or mutably (`&mut T`) without copying.

/// Borrows a string slice (`&str`) without taking ownership of the caller's `String`.
/// In Laravel Rust, route parameters and request headers are commonly borrowed as `&str`.
pub fn format_route_path(prefix: &str, slug: &str) -> String {
    let clean_prefix = prefix.trim_matches('/');
    let clean_slug = slug.trim_matches('/');
    format!("/{clean_prefix}/{clean_slug}")
}

/// Mutably borrows (`&mut String`) to append in place—no new allocation returned.
pub fn append_query_param(url: &mut String, key: &str, value: &str) {
    let separator = if url.contains('?') { '&' } else { '?' };
    url.push(separator);
    url.push_str(key);
    url.push('=');
    url.push_str(value);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrows_strings_without_moving_ownership() {
        let prefix = String::from("/api/v1/");
        let slug = String::from("posts");

        // Passing `&prefix` borrows it; `prefix` remains valid afterward.
        let full_path = format_route_path(&prefix, &slug);

        assert_eq!(full_path, "/api/v1/posts");
        assert_eq!(prefix, "/api/v1/");
    }

    #[test]
    fn mutates_url_in_place_via_mutable_borrow() {
        let mut url = String::from("/users");
        append_query_param(&mut url, "active", "true");
        append_query_param(&mut url, "page", "2");

        assert_eq!(url, "/users?active=true&page=2");
    }
}
