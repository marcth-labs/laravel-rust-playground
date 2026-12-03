//! Structs, `impl` blocks, Enums with data payloads, and `match`.
//!
//! PHP combines data and behavior inside `class`. Rust separates data (`struct`)
//! from methods (`impl`), and models state machines with data-carrying `enum`s.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct User {
    pub id: u64,
    pub email: String,
    pub is_admin: bool,
}

impl User {
    /// Associated function (like PHP `public static function` or `__construct`).
    pub fn new(id: u64, email: impl Into<String>, is_admin: bool) -> Self {
        Self {
            id,
            email: email.into(),
            is_admin,
        }
    }

    /// Method borrowing `&self` immutably (like PHP `$this->...` read-only method).
    pub fn role_label(&self) -> &'static str {
        if self.is_admin { "admin" } else { "member" }
    }
}

/// Rust enums can hold different data per variant—impossible in standard PHP enums
/// without separate DTO classes.
#[derive(Debug, PartialEq, Eq)]
pub enum AuthState {
    Guest,
    Authenticated(User),
    Suspended { reason: String },
}

pub fn describe_session(state: &AuthState) -> String {
    match state {
        AuthState::Guest => String::from("Please sign in."),
        AuthState::Authenticated(user) => {
            format!("Signed in as {} ({})", user.email, user.role_label())
        }
        AuthState::Suspended { reason } => format!("Account suspended: {reason}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_user_and_matches_auth_states() {
        let guest = AuthState::Guest;
        assert_eq!(describe_session(&guest), "Please sign in.");

        let admin = User::new(1, "dev@example.com", true);
        let session = AuthState::Authenticated(admin);
        assert_eq!(
            describe_session(&session),
            "Signed in as dev@example.com (admin)"
        );

        let locked = AuthState::Suspended {
            reason: String::from("billing overdue"),
        };
        assert_eq!(
            describe_session(&locked),
            "Account suspended: billing overdue"
        );
    }
}
