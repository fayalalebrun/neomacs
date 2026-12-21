//! A trivial regexp is a literal search, including in a unibyte buffer.
//!
//! GNU `search_buffer` (`src/search.c:1533-1537`) sends a regexp with no
//! special characters through `search_buffer_non_re` when
//! `search-spaces-regexp` is nil.  `trivial_regexp_p` is
//! `src/search.c:1108-1135`.  For a multibyte pattern and a unibyte buffer,
//! `search_buffer_non_re` converts the pattern with `copy_text`
//! (`src/search.c:1336-1343`), so U+00E9 becomes byte `0xE9`.
//!
//! Neomacs takes its literal fast path only when case-fold is off or the
//! literal is ASCII (`crates/neovm-text/src/emacs_core/text/regex/mod.rs:3121-3124`),
//! then searches those multibyte bytes without coercing them to the unibyte
//! buffer (`mod.rs:4765-4772`).  `search-forward` does coerce
//! (`mod.rs:4541-4542`, `str_to_unibyte` in `emacs_char/mod.rs:873-881`).
//! With case-fold on, the search falls through to the regexp engine, whose
//! `regex_char_to_unibyte` accepts only ASCII and eight-bit characters
//! (`regex/emacs.rs:5733-5738`, used at `emacs.rs:6249-6251`).

use crate::common::assert_oracle_parity_expect;
use crate::common::return_if_neovm_enable_oracle_proptest_not_set;

#[test]
fn oracle_unibyte_buffer_trivial_regexp_matches_latin1_byte() {
    return_if_neovm_enable_oracle_proptest_not_set!();

    let form = r#"(with-temp-buffer
  (set-buffer-multibyte nil)
  (insert (unibyte-string #xe9 ?q))
  (goto-char (point-min))
  (list (let ((case-fold-search nil))
          (goto-char (point-min))
          (re-search-forward "é" nil t))
        (let ((case-fold-search t))
          (goto-char (point-min))
          (re-search-forward "éq" nil t))
        (progn
          (goto-char (point-min))
          (search-forward "é" nil t))
        (let ((case-fold-search nil))
          (goto-char (point-min))
          (looking-at "é"))))"#;

    // GNU Emacs 31.1: both trivial searches and `search-forward` succeed;
    // `looking-at` stays nil because it uses the regexp matcher, and
    // U+00E9 is not the unibyte character 233.  Neomacs returns
    // (nil nil 2 nil).
    let expect = expect_test::expect![[r#""OK (2 3 2 nil)""#]];
    assert_oracle_parity_expect(form, expect);
}
