//! A byte-code object's docstring slot is one string object.
//!
//! GNU `Fmake_byte_code` (`src/alloc.c:3569-3571`) stores the docstring
//! argument in the closure vector.  `aref` returns that same object on
//! every read, and `make-closure` (`src/alloc.c:3598-3604`) copies the
//! prototype slots, so the instance shares the prototype's docstring.
//!
//! Neomacs keeps the docstring as a cloned `LispString` and rebuilds a
//! fresh string on each `aref` of slot 4
//! (`crates/neovm-eval/src/emacs_core/lisp/native/builtins/cons_list.rs:113-116`).

use crate::common::assert_oracle_parity_expect;
use crate::common::return_if_neovm_enable_oracle_proptest_not_set;

#[test]
fn oracle_bytecode_docstring_slot_is_eq_stable() {
    return_if_neovm_enable_oracle_proptest_not_set!();

    let form = r#"(let* ((proto (make-byte-code 0 "\300\207" [V0] 1 "Doc."))
       (c (make-closure proto 1)))
  (list (eq (aref proto 4) (aref proto 4))
        (eq (aref c 4) (aref proto 4))
        (aref c 4)))"#;

    // GNU Emacs 31.1: (t t "Doc.").  Neomacs: (nil nil "Doc.").
    let expect = expect_test::expect![[r#""OK (t t \"Doc.\")""#]];
    assert_oracle_parity_expect(form, expect);
}
