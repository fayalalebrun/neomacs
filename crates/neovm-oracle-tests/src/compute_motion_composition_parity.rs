//! GNU Emacs 31.1 parity for `compute-motion` across a composition.
//!
//! Source contract (`src/indent.c`, mirror
//! `a360712c9d272d950d8d8255ef74570f7e90b7d9`):
//! `compute_motion` advances a composition as one display element, adding
//! the composition width rather than each component character
//! (`indent.c:1646-1665`).
//!
//! Neomacs `compute-motion` walks buffer characters and adds each
//! character width
//! (`crates/neovm-edit/src/emacs_core/editing/indent/mod.rs:4097-4103`,
//! `4021-4023`), so a two-character composition counts as two columns.

use crate::common::assert_oracle_parity_expect;
use crate::common::return_if_neovm_enable_oracle_proptest_not_set;

#[test]
fn oracle_compute_motion_counts_composition_as_one_glyph() {
    return_if_neovm_enable_oracle_proptest_not_set!();

    let form = r#"(with-temp-buffer
  (insert "abc")
  (compose-region 1 3 ?X)
  (compute-motion 1 '(0 . 0) (point-max) '(80 . 5) 80 nil nil))"#;

    // GNU Emacs 31.1 counts the composition of "ab" as one column, then "c".
    // Neomacs yields (4 3 0 2 nil).
    let expect = expect_test::expect![[r#""OK (4 2 0 1 nil)""#]];
    assert_oracle_parity_expect(form, expect);
}
