//! GNU Emacs 31.1 parity for UTF-8 sequences that are not Unicode scalar values.
//!
//! Source contract (`src/coding.c`, `decode_coding_utf_8`, mirror
//! `a360712c9d272d950d8d8255ef74570f7e90b7d9`):
//! - A 3-octet sequence whose code is below `0x800`, or in the surrogate
//!   range `0xD800..0xE000`, is rejected (`coding.c:1371-1377`).
//! - Rejection rewinds to the leading byte and emits one eight-bit character
//!   per raw byte (`invalid_code:`, `coding.c:1414-1418`, `BYTE8_TO_CHAR`).
//!
//! Neomacs `decode_via_utf8` (`crates/neovm-text/src/encoding.rs:1296-1298`)
//! accepts any continuation-well-formed sequence whose code is `<= max`, so
//! a surrogate, an overlong 3-octet form, and CESU-8 decode as scalar
//! characters instead of eight-bit raw bytes.

use crate::common::assert_oracle_parity_expect;
use crate::common::return_if_neovm_enable_oracle_proptest_not_set;

#[test]
fn oracle_utf8_decode_rejects_surrogate_overlong_and_cesu8() {
    return_if_neovm_enable_oracle_proptest_not_set!();

    // `append` forces a fresh character list so the comparison is the decoded
    // code points, not string identity.
    let form = r#"(list
  (append (decode-coding-string (unibyte-string #xed #xa0 #x80) 'utf-8) nil)
  (append (decode-coding-string (unibyte-string #xe0 #x80 #xaf) 'utf-8) nil)
  (append (decode-coding-string (unibyte-string #xed #xa0 #xbd #xed #xb8 #x80) 'utf-8) nil))"#;

    // GNU Emacs 31.1: three eight-bit chars for the surrogate and the overlong
    // form, and six eight-bit chars for the CESU-8 pair.  Neomacs yields
    // `(55296)`, `(47)`, and `(55357 56832)`.
    let expect = expect_test::expect![[
        r#""OK ((4194285 4194208 4194176) (4194272 4194176 4194223) (4194285 4194208 4194237 4194285 4194232 4194176))""#
    ]];
    assert_oracle_parity_expect(form, expect);
}
