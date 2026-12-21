//! GNU Emacs 31.1 parity for `make-sparse-keymap` menu names.
//!
//! Source contract (`src/keymap.c:110-125`, mirror
//! `a360712c9d272d950d8d8255ef74570f7e90b7d9`):
//! any non-nil STRING is stored as the keymap's cdr, including a non-string
//! such as `t` or a symbol.  The docstring calls the argument a menu name,
//! but the C code only tests `!NILP (string)`.
//!
//! Neomacs keeps the prompt only when it is a string
//! (`crates/neovm-eval/src/emacs_core/lisp/native/builtins/keymaps.rs:295-303`).

use crate::common::assert_oracle_parity_expect;
use crate::common::return_if_neovm_enable_oracle_proptest_not_set;

#[test]
fn oracle_make_sparse_keymap_keeps_non_string_prompt() {
    return_if_neovm_enable_oracle_proptest_not_set!();

    let form = r#"(list (make-sparse-keymap t)
      (cdr (make-sparse-keymap 'menu))
      (cdr (make-sparse-keymap 1))
      (make-sparse-keymap "menu")
      (make-sparse-keymap nil))"#;

    // GNU Emacs 31.1 stores every non-nil prompt.
    // Neomacs yields ((keymap) nil nil (keymap "menu") (keymap)).
    let expect =
        expect_test::expect![[r#""OK ((keymap t) (menu) (1) (keymap \"menu\") (keymap))""#]];
    assert_oracle_parity_expect(form, expect);
}
