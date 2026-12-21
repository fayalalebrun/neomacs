//! GNU Emacs 31.1 parity for the `coding-category-*` Lisp variables.
//!
//! Source contract (`src/coding.c`, mirror
//! `a360712c9d272d950d8d8255ef74570f7e90b7d9`):
//! - Each category symbol is interned into `Vcoding_category_table`
//!   (`coding.c:11844-11887`).
//! - `syms_of_coding` binds every category variable to `no-conversion`
//!   (`coding.c:12285-12286`).
//! - `set-coding-system-priority` then stores the chosen coding system on
//!   that symbol (`coding.c:10911`).  After `set-language-environment`,
//!   `coding-category-raw-text` is `raw-text` (`lisp/international/mule-cmds.el:1857-1864`).
//!
//! Neomacs keeps the category table inside the coding manager
//! (`crates/neovm-text/src/emacs_core/text/coding/bootstrap.rs:370-391`)
//! and never binds the Lisp variables, so `boundp` is nil and reading
//! `coding-category-raw-text` signals `void-variable`.

use crate::common::assert_oracle_parity_expect;
use crate::common::return_if_neovm_enable_oracle_proptest_not_set;

#[test]
fn oracle_coding_category_variables_are_bound() {
    return_if_neovm_enable_oracle_proptest_not_set!();

    let form = r#"(list
  (boundp 'coding-category-utf-8-auto)
  (boundp 'coding-category-raw-text)
  (and (boundp 'coding-category-raw-text) coding-category-raw-text)
  (and (boundp 'coding-category-sjis) coding-category-sjis)
  (coding-system-category 'raw-text))"#;

    // GNU Emacs 31.1: (t t raw-text no-conversion coding-category-raw-text).
    // Neomacs yields (nil nil nil nil coding-category-raw-text).
    let expect =
        expect_test::expect![[r#""OK (t t raw-text no-conversion coding-category-raw-text)""#]];
    assert_oracle_parity_expect(form, expect);
}
