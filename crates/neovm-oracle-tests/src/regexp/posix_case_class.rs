//! POSIX `[[:upper:]]` and `[[:lower:]]` follow the case table, not Unicode.
//!
//! GNU `regex-emacs.c:136-138` defines `ISUPPER` as `uppercasep` and
//! `ISLOWER` as `lowercasep`.  `uppercasep` (`src/buffer.h:1666-1670`) is
//! true when `downcase` changes the character; `lowercasep`
//! (`src/buffer.h:1673-1677`) is true when the character is not uppercase
//! and `upcase` changes it.  Titlecase `ǅ` (U+01C5) downcases, so GNU
//! matches `[[:upper:]]`.  `İ` (U+0130) and `ı` (U+0131) do not satisfy
//! those predicates in the standard case table.
//!
//! Neomacs `PosixClassCaseMode::matches_upper` / `matches_lower`
//! (`crates/neovm-text/src/emacs_core/text/regex/emacs.rs:5772-5783`) use
//! Rust `char::is_uppercase` and `char::is_lowercase`, consulted from
//! `posix_class_matches` (`emacs.rs:5838`, `emacs.rs:5852`).

use crate::common::assert_oracle_parity_expect;
use crate::common::return_if_neovm_enable_oracle_proptest_not_set;

#[test]
fn oracle_posix_upper_lower_follows_case_table() {
    return_if_neovm_enable_oracle_proptest_not_set!();

    let form = r#"(let ((case-fold-search nil))
  (list (string-match "[[:upper:]]" "ǅ")
        (string-match "[[:upper:]]" "ᾈ")
        (string-match "[[:upper:]]" "İ")
        (string-match "[[:lower:]]" "ı")))"#;

    // GNU Emacs 31.1: titlecase letters match upper; dotted and dotless I
    // match neither class.  Neomacs returns (nil nil 0 0).
    let expect = expect_test::expect![[r#""OK (0 0 nil nil)""#]];
    assert_oracle_parity_expect(form, expect);
}
