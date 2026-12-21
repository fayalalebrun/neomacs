//! Byte-code execution reads the live constants vector.
//!
//! GNU `Fmake_byte_code` stores the constants vector argument itself
//! (`src/alloc.c:3569-3571`).  The interpreter loads that vector on entry
//! (`src/bytecode.c:504`) and indexes it, so a later `aset` is visible to
//! the next `funcall`.  `Fmake_closure` copies the prototype's constant
//! vector (`src/alloc.c:3587-3604`) and execution still reads that copy.
//!
//! Neomacs copies the vector into its own constant pool at construction
//! (`crates/neovm-eval/src/emacs_core/lisp/native/builtins/symbols.rs:6240-6241`)
//! and the interpreter reads that pool (`bytecode/vm.rs:6554`).  `aref`
//! returns the original vector, but `aset` into it does not change the
//! value the function pushes.

use crate::common::assert_oracle_parity_expect;
use crate::common::return_if_neovm_enable_oracle_proptest_not_set;

#[test]
fn oracle_bytecode_constants_aset_is_seen_by_funcall() {
    return_if_neovm_enable_oracle_proptest_not_set!();

    let form = r#"(let* ((v (vector 42))
       (f (make-byte-code 0 (unibyte-string 192 135) v 1))
       (proto (make-byte-code 257 "\211\300\\\207" [V0] 3))
       (c (make-closure proto 3))
       (before (funcall c 1))
       (cv (aref c 2)))
  (aset v 0 43)
  (aset cv 0 99)
  (list (funcall f) (funcall c 1) before (eq v (aref f 2))))"#;

    // GNU Emacs 31.1 sees both mutations: the plain function returns 43 and
    // the closure returns 100.  Neomacs returns (42 4 4 t).
    let expect = expect_test::expect![[r#""OK (43 100 4 t)""#]];
    assert_oracle_parity_expect(form, expect);
}
