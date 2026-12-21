//! GNU Emacs 31.1 parity for `compute-motion` PREVHPOS before ZV.
//!
//! Source contract (`src/indent.c`, mirror
//! `a360712c9d272d950d8d8255ef74570f7e90b7d9`):
//! `compute_motion` stops at TO by stepping onto the character at TO and
//! then rewinding, which leaves `prev_hpos` equal to the column at TO
//! (`indent.c:1531-1539`, `1584`). A scan that reaches ZV breaks before
//! that update (`indent.c:1581-1582`) and returns the earlier `prev_hpos`
//! (`indent.c:1835-1838`).
//!
//! Neomacs scans the half-open span `[FROM, TO)` and records `prev_hpos`
//! as the column before the last consumed character
//! (`crates/neovm-edit/src/emacs_core/editing/indent/mod.rs:3868`,
//! `4008`). When TO is before `point-max`, that column is one less than
//! GNU's PREVHPOS. A scan that ends at `point-max` already agrees.

use crate::common::assert_oracle_parity_expect;
use crate::common::return_if_neovm_enable_oracle_proptest_not_set;

#[test]
fn oracle_compute_motion_prevhpos_stops_at_to_before_zv() {
    return_if_neovm_enable_oracle_proptest_not_set!();

    let form = r#"(with-temp-buffer
  (insert "abcdef")
  (list (compute-motion 1 '(0 . 0) 4 '(80 . 5) 80 nil nil)
        (compute-motion 1 '(0 . 0) (point-max) '(80 . 5) 80 nil nil)))"#;

    // GNU Emacs 31.1 reports PREVHPOS 3 when the scan stops at position 4,
    // and PREVHPOS 5 when the scan reaches point-max.
    // Neomacs yields ((4 3 0 2 nil) (7 6 0 5 nil)).
    let expect = expect_test::expect![[r#""OK ((4 3 0 3 nil) (7 6 0 5 nil))""#]];
    assert_oracle_parity_expect(form, expect);
}
