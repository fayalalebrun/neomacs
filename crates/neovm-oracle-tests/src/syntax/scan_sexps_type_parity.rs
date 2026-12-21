//! GNU Emacs 31.1 parity for `scan-sexps` argument types.
//!
//! Source contract (`src/syntax.c:3085-3086`, mirror
//! `a360712c9d272d950d8d8255ef74570f7e90b7d9`):
//! both FROM and COUNT are checked with `CHECK_FIXNUM`, so a bad argument
//! signals `(wrong-type-argument fixnump VALUE)`.
//!
//! Neomacs reports `number-or-marker-p` for FROM and `integerp` for COUNT
//! (`crates/neovm-text/src/emacs_core/text/syntax/mod.rs:7246-7261`).

use crate::common::assert_oracle_parity_expect;
use crate::common::return_if_neovm_enable_oracle_proptest_not_set;

#[test]
fn oracle_scan_sexps_rejects_non_fixnums_with_fixnump() {
    return_if_neovm_enable_oracle_proptest_not_set!();

    let form = r#"(with-temp-buffer
  (insert "(a)")
  (list
    (condition-case e (scan-sexps t 1) (error e))
    (condition-case e (scan-sexps 1 t) (error e))
    (condition-case e (scan-sexps 1.0 1) (error e))))"#;

    // GNU Emacs 31.1: fixnump for FROM, COUNT, and a float FROM.
    // Neomacs yields number-or-marker-p, integerp, and number-or-marker-p.
    let expect = expect_test::expect![[
        r#""OK ((wrong-type-argument fixnump t) (wrong-type-argument fixnump t) (wrong-type-argument fixnump 1.0))""#
    ]];
    assert_oracle_parity_expect(form, expect);
}
