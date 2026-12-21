//! GNU Emacs 31.1 parity for `vertical-motion` under integer
//! `selective-display`.
//!
//! Source contract (`src/indent.c`, mirror
//! `a360712c9d272d950d8d8255ef74570f7e90b7d9`):
//! batch `vertical-motion` uses `vmotion` (`indent.c:2280-2284`), and
//! `compute_motion` hides a line whose indentation is at least the
//! integer `selective-display` value (`indent.c:1737-1754`,
//! `1097-1105`).
//!
//! Neomacs `vertical-motion` walks screen lines through
//! `next_screen_line_scan`
//! (`crates/neovm-edit/src/emacs_core/editing/indent/mod.rs:1528-1533`,
//! `830-848`) and does not hide lines indented past an integer
//! `selective-display`, so the hidden line still counts as a motion step.

use crate::common::assert_oracle_parity_expect;
use crate::common::return_if_neovm_enable_oracle_proptest_not_set;

#[test]
fn oracle_vertical_motion_skips_selective_display_lines() {
    return_if_neovm_enable_oracle_proptest_not_set!();

    let form = r#"(with-temp-buffer
  (insert "a\nb\n  c\nd")
  (setq selective-display 2)
  (goto-char 1)
  (list (vertical-motion 3) (point) (current-column)
        (compute-motion 1 '(0 . 0) (point-max) '(80 . 20) 80 nil nil)))"#;

    // GNU Emacs 31.1 hides the line indented by two spaces, so three
    // downward steps land on the final "d" line.
    // Neomacs yields (3 9 0 (10 1 3 0 nil)).
    let expect = expect_test::expect![[r#""OK (2 10 1 (10 1 2 0 nil))""#]];
    assert_oracle_parity_expect(form, expect);
}
