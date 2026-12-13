use wiki::wikitext::copies::Copies;

const SOURCE: &str = "{{{{{1<noinclude>|Ability data</noinclude>}}}|Hextech Capacitor|{{{2|}}}
|champion     = Jayce
|skill        = I
|cooldown     = {{ap|10 to 5}}
}}";

const COPY: &str = "{{{{{1<noinclude>|Ability data</noinclude>}}}|Hextech Capacitor 2|{{{2|}}}
|champion     = Jayce
|skill        = {{Data Jayce/Hextech Capacitor|pst2|skill}}
|cooldown     = {{Data Jayce/Hextech Capacitor|pst2|cooldown}}
}}";

#[test]
fn copied_fields_take_the_value_of_their_page() {
    let copies = Copies::new([SOURCE, COPY]);
    let resolved = copies.resolve(COPY).unwrap();

    assert!(resolved.contains("skill=I"), "{resolved}");
    assert!(resolved.contains("cooldown={{ap|10 to 5}}"), "{resolved}");
    assert!(!resolved.contains("pst2"), "{resolved}");
}

#[test]
fn pages_without_copies_are_kept() {
    assert!(Copies::new([SOURCE, COPY]).resolve(SOURCE).is_none());
}

#[test]
fn copies_of_unknown_pages_are_kept() {
    let resolved = Copies::new([COPY]).resolve(COPY).unwrap();
    assert!(resolved.contains("pst2"), "{resolved}");
}
