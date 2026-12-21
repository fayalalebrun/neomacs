//! GNU Emacs 31.1 parity for string `replace-match` case transfer.
//!
//! Source contract (`src/search.c`, `src/buffer.h`, mirror
//! `a360712c9d272d950d8d8255ef74570f7e90b7d9`):
//! with FIXEDCASE nil, `Freplace_match` classifies the matched text with
//! `uppercasep` / `lowercasep` (`search.c:2430-2508`). Those predicates
//! follow the case table: a character is uppercase when `downcase` changes
//! it (`buffer.h:1667-1676`). The replacement is then upcased or left
//! alone (`search.c:2608-2611`).
//!
//! Character `downcase` of U+0130 LATIN CAPITAL LETTER I WITH DOT ABOVE
//! stays U+0130, so GNU does not treat that match as uppercase. U+01C5
//! LATIN CAPITAL LETTER D WITH SMALL LETTER Z WITH CARON downcases, so
//! GNU upcases the replacement.
//!
//! The string path in Neomacs classifies with Rust `char::is_uppercase`
//! and `char::is_lowercase`
//! (`crates/neovm-text/src/emacs_core/text/casefiddle/mod.rs:1293-1299`,
//! called from `crates/neovm-text/src/emacs_core/text/search/mod.rs:606-607`),
//! so U+0130 upcases the replacement and U+01C5 does not.

use crate::common::assert_oracle_parity_expect;
use crate::common::return_if_neovm_enable_oracle_proptest_not_set;

#[test]
fn oracle_string_replace_match_follows_case_table_predicates() {
    return_if_neovm_enable_oracle_proptest_not_set!();

    let form = r#"(list
  (progn (string-match "İ" "İ") (replace-match "ab" nil nil "İ"))
  (progn (string-match "ǅ" "ǅ") (replace-match "ab" nil nil "ǅ"))
  (replace-regexp-in-string "İ" "ab" "İ")
  (with-temp-buffer
    (insert "İ")
    (goto-char 1)
    (re-search-forward "İ")
    (replace-match "ab")
    (buffer-string)))"#;

    // GNU Emacs 31.1 leaves the dotted-I replacement unchanged and upcases
    // the titlecase replacement. Buffer replace-match already agrees.
    // Neomacs yields ("AB" "ab" "AB" "ab").
    let expect = expect_test::expect![[r#""OK (\"ab\" \"AB\" \"ab\" \"ab\")""#]];
    assert_oracle_parity_expect(form, expect);
}
