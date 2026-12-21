use codec::{EntityKind, Error, FormulaDb, ParseError};

// One champion with a formula encoding the constant 42.
const FORMULA_BYTES: [u8; 40] = {
    let mut bytes = [0; 40];
    bytes[0] = b'F';
    bytes[1] = b'B';
    bytes[2] = b'C';
    bytes[3] = b'1';
    bytes[4] = codec::VERSION;
    bytes[6] = 24;
    bytes[12] = 1;
    bytes[18] = 1;
    bytes[34] = 2;
    bytes[39] = 42;
    bytes
};
const FORMULA: FormulaDb<'static> = match FormulaDb::new(&FORMULA_BYTES) {
    Ok(db) => db,
    Err(_) => panic!("invalid formula fixture"),
};
#[test]
fn codec_lookups_accept_the_shared_entity_kind() {
    let kind: types::EntityKind = EntityKind::Champion;
    assert_eq!(kind, types::EntityKind::Champion);
}

const _: () = {
    assert!(!core::mem::needs_drop::<ParseError>());
    assert!(FormulaDb::new(&[]).is_err());
    assert!(matches!(FORMULA.champion_formula_id(0, 0), Some(0)));
    assert!(matches!(FORMULA.formula_bytes(0), Some([0, 42])));
    assert!(FORMULA.u16_at(usize::MAX).is_err());
    assert!(FORMULA.u32_at(usize::MAX).is_err());

    let mut bytes = FORMULA_BYTES;
    bytes[0] = 0;
    assert!(FormulaDb::new(&bytes).is_err());
    bytes = FORMULA_BYTES;
    bytes[34] = 3; // Formula extends beyond the data section.
    assert!(FormulaDb::new(&bytes).is_err());
    bytes = FORMULA_BYTES;
    bytes[30] = 2;
    bytes[34] = 1; // Descending offsets.
    assert!(FormulaDb::new(&bytes).is_err());
};

#[test]
fn const_databases_match_runtime() {
    let runtime = FormulaDb::new(&FORMULA_BYTES).unwrap();
    assert_eq!(FORMULA.formula_bytes(0), runtime.formula_bytes(0));
}

#[test]
fn truncated_databases_are_rejected() {
    for len in 0..FORMULA_BYTES.len() {
        assert!(
            FormulaDb::new(&FORMULA_BYTES[..len]).is_err(),
            "formula length {len}"
        );
    }
}

#[test]
fn parse_error_converts_to_runtime_error() {
    let error: Error = ParseError::Corrupt("test").into();
    assert!(matches!(error, Error::Corrupt("test")));
}
