# Changelog

## 0.2.0

- Chord degrees come from the key's scale: in A minor, F and G are no longer "Chromatic", and notes outside a key are no longer given a degree. New `ChordFunction::Subtonic`.
- Pitch numbers of 12 and above wrap instead of overflowing or naming the wrong note.
- `diatonic_ratio`, `chromatic_ratio` and `score` return `Option<f64>`: `None` with no notes (was a perfect 1.0).
- The coherence display shows a real percentage (a fully diatonic line read "1.0pct").
- The tonal centre is "strong" only when it beats every other pitch; a direct modulation gets no pivot bonus.
- Licence: MIT.
