use agent_harmonic_field::*;

fn minor_a() -> KeySignature {
    KeySignature::from_field(HarmonicField::minor(9), 0)
}

#[test]
fn minor_key_six_and_seven_are_diatonic() {
    let k = minor_a();
    assert_eq!(ChordFunction::from_root(5, &k), ChordFunction::Submediant);
    assert_ne!(ChordFunction::from_root(7, &k), ChordFunction::Chromatic);
    // E flat is outside C major, so it is not the mediant
    assert_eq!(
        ChordFunction::from_root(3, &KeySignature::c_major()),
        ChordFunction::Chromatic
    );
}

#[test]
fn large_pitch_numbers_wrap() {
    assert_eq!(HarmonicField::major(12).name, "C Major");
    assert_eq!(
        HarmonicField::major(255).scale,
        HarmonicField::major(3).scale
    );
}

#[test]
fn coherence_display_is_a_percentage_and_empty_is_not_perfect() {
    let mut c = FieldCoherence::new(HarmonicField::major(0));
    assert!(!format!("{c}").contains("1.0pct"), "empty: {c}");
    c.record_all(&[0, 2, 4]);
    assert!(format!("{c}").contains("100.0"), "{c}");
}

#[test]
fn tonal_center_is_not_strong_on_a_tie() {
    let mut c = FieldCoherence::new(HarmonicField::major(7));
    c.record_all(&[0, 7]);
    assert!(!c.tonal_center_is_strong());
}
