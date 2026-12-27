use strum::IntoEnumIterator;
use types::*;

const KEYS: [Key; 5] = [Key::P, Key::Q, Key::W, Key::E, Key::R];

#[test]
fn every_ability_id_reads_back_its_text() {
    for key in KEYS {
        for name in AbilityName::iter() {
            let id = AbilityId::from_key_fn(key)(name);
            assert_eq!(id.to_string().parse(), Ok(id), "{id:?}");
        }
    }
}

#[test]
fn ability_id_text_drops_void_and_underscores() {
    assert_eq!(AbilityId::Q(AbilityName::Void).to_string(), "Q");
    assert_eq!(AbilityId::Q(AbilityName::_1).to_string(), "Q1");
    assert_eq!(AbilityId::E(AbilityName::Min).to_string(), "EMin");
    assert_eq!(AbilityId::R(AbilityName::_2Max).to_string(), "R2Max");
    assert_eq!(AbilityId::Q(AbilityName::Mega).to_string(), "QMega");
}

#[test]
fn ability_id_rejects_other_text() {
    for text in [
        "",
        "X",
        "q",
        "QVoid",
        "Q_1",
        "Q9",
        "PMonster1",
        "Q1Mid",
        "Q11111111111111111111",
    ] {
        assert_eq!(
            text.parse::<AbilityId>(),
            Err(ParseAbilityIdError),
            "{text:?}"
        );
    }
}

#[cfg(feature = "serde")]
#[test]
fn ability_id_is_a_json_string() {
    let id = AbilityId::W(AbilityName::_3Min);
    assert_eq!(serde_json::to_string(&id).unwrap(), r#""W3Min""#);
    assert_eq!(serde_json::from_str::<AbilityId>(r#""W3Min""#).unwrap(), id);
    assert!(serde_json::from_str::<AbilityId>(r#"{"W":"_3Min"}"#).is_err());
}

#[test]
fn casts_keep_the_number_of_the_name() {
    use AbilityName::*;

    for [name, min, max] in [
        [Void, Min, Max],
        [_1, _1Min, _1Max],
        [_2, _2Min, _2Max],
        [_3, _3Min, _3Max],
        [_4, _4Min, _4Max],
        [_5, _5Min, _5Max],
        [_6, _6Min, _6Max],
    ] {
        for from in [name, min, max] {
            assert_eq!(from.cast_min(), min, "{from:?}");
            assert_eq!(from.cast_max(), max, "{from:?}");
        }
    }
}
