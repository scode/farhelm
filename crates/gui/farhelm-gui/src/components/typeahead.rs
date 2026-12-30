//! Prefix matching for choice dropdowns and the launcher's Host picker (R-DB88V).
//! The caller owns the highlight and decides which rows can take it.

use std::time::{Duration, SystemTime};

use gpui::Keystroke;

/// Measured from the most recent character, including one that didn't match.
pub(crate) const TYPEAHEAD: Duration = Duration::from_secs(1);

/// Use the text the key produced, including Shift. Space belongs to the control's activation keys.
pub(crate) fn typeahead_char(keystroke: &Keystroke) -> Option<&str> {
    let modifiers = &keystroke.modifiers;
    if modifiers.control
        || modifiers.alt
        || modifiers.platform
        || modifiers.function
        || matches!(keystroke.key.as_str(), "enter" | "space" | "tab" | "escape")
    {
        return None;
    }
    let text = keystroke.key_char.as_deref()?;
    let mut chars = text.chars();
    let first = chars.next()?;
    (!first.is_control() && !first.is_whitespace() && chars.next().is_none()).then_some(text)
}

/// A label and the same text typed one key at a time must compare alike. Lowercasing the whole
/// label can turn Σ into final ς, while a single Σ becomes σ. Match both lowercase forms too.
fn match_text(text: &str) -> String {
    text.chars()
        .flat_map(char::to_lowercase)
        .map(|ch| if ch == 'ς' { 'σ' } else { ch })
        .collect()
}

/// Keep the prefix for one open list. Its choices can change, so keep no index here.
#[derive(Default)]
pub(crate) struct Typeahead {
    typed: Option<(String, SystemTime)>,
}

impl Typeahead {
    /// Start a fresh prefix on the next character even if the pause was short.
    pub(crate) fn clear(&mut self) {
        self.typed = None;
    }

    /// Find the first match for the extended prefix. Only if that fails can a repeated key cycle
    /// past `current`, so typing 22 can reach 22:00. A missing name keeps its row index but can't match.
    /// Pass the character from [`typeahead_char`] and the time from [`crate::ticker::wall_now`].
    pub(crate) fn advance(
        &mut self,
        letter: &str,
        now: SystemTime,
        current: Option<usize>,
        candidates: &[Option<impl AsRef<str>>],
    ) -> Option<usize> {
        let previous = self
            .typed
            .take()
            .filter(|(_, at)| now.duration_since(*at).unwrap_or_default() <= TYPEAHEAD)
            .map(|(prefix, _)| prefix)
            .unwrap_or_default();
        let letter = match_text(letter);
        let combined = format!("{previous}{letter}");
        let names: Vec<_> = candidates
            .iter()
            .map(|name| name.as_ref().map(|name| match_text(name.as_ref())))
            .collect();
        let matches = |index: usize, prefix: &str| {
            names[index]
                .as_ref()
                .is_some_and(|name| name.starts_with(prefix))
        };
        let found = (0..names.len()).find(|&index| matches(index, &combined));
        // One key can lowercase to several characters (İ). Compare whole keys, even after a
        // successful doubled prefix, so a third press can still cycle.
        if found.is_none()
            && !previous.is_empty()
            && previous.trim_start_matches(&letter).is_empty()
        {
            let start = current.map_or(0, |index| index + 1);
            let next = (0..names.len())
                .map(|offset| (start + offset) % names.len())
                .find(|&index| matches(index, &letter));
            self.typed = Some((letter, now));
            return next;
        }

        // Keep misses too, so the tail of a mistyped name doesn't silently start a new search.
        // Bound storage by the longest name in the same lowercase spelling used for comparison.
        let longest = names.iter().flatten().map(String::len).max().unwrap_or(0);
        let kept = if combined.len() <= longest {
            combined
        } else {
            previous
        };
        self.typed = Some((kept, now));
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::UNIX_EPOCH;

    /// A missed final sigma would leave Enter pointing at the first label even after the user
    /// typed the second label in full. Both spellings must move the highlight to the second row.
    #[test]
    fn final_sigma_matches_a_label_typed_one_key_at_a_time() {
        for names in [[Some("ΟΔΟΣ"), Some("ΟΣ")], [Some("οδός"), Some("ος")]] {
            for (first, last) in [("Ο", "Σ"), ("ο", "ς"), ("ο", "σ")] {
                let mut typed = Typeahead::default();
                assert_eq!(typed.advance(first, UNIX_EPOCH, None, &names), Some(0));
                assert_eq!(typed.advance(last, UNIX_EPOCH, Some(0), &names), Some(1));
            }
        }
    }

    /// An hour can start with two identical digits. Cycling first would skip midnight and 22:00.
    #[test]
    fn a_two_digit_hour_takes_precedence_over_cycling() {
        let hours = [
            Some("00:00"),
            Some("08:00"),
            Some("20:00"),
            Some("21:00"),
            Some("22:00"),
        ];
        for (first, second, start, end) in [("0", "8", 0, 1), ("0", "0", 0, 0), ("2", "2", 2, 4)] {
            let mut typed = Typeahead::default();
            assert_eq!(typed.advance(first, UNIX_EPOCH, None, &hours), Some(start));
            assert_eq!(
                typed.advance(second, UNIX_EPOCH, Some(start), &hours),
                Some(end)
            );
        }
    }

    /// Lowercasing İ expands it to two characters. A repeated press must still cycle and wrap,
    /// skipping unavailable rows without renumbering the remaining ones.
    #[test]
    fn repeated_whole_keys_cycle_when_the_prefix_fails() {
        for (key, names) in [
            ("a", [None, Some("Alpha"), None, Some("atlas")]),
            ("İ", [None, Some("İlk"), None, Some("İki")]),
        ] {
            let mut typed = Typeahead::default();
            let mut current = None;
            for expected in [1, 3, 1] {
                current = typed.advance(key, UNIX_EPOCH, current, &names);
                assert_eq!(current, Some(expected));
            }
        }
    }

    /// The third press can exhaust the prefix even if the second had a real match.
    #[test]
    fn cycling_after_a_doubled_prefix_keeps_one_key() {
        let names = [Some("aardvark"), Some("atlas")];
        let mut typed = Typeahead::default();
        assert_eq!(typed.advance("a", UNIX_EPOCH, None, &names), Some(0));
        assert_eq!(typed.advance("A", UNIX_EPOCH, Some(0), &names), Some(0));
        assert_eq!(typed.advance("a", UNIX_EPOCH, Some(0), &names), Some(1));
        assert_eq!(typed.advance("t", UNIX_EPOCH, Some(1), &names), Some(1));
    }

    /// A miss still extends the search at exactly one second. Only a longer pause frees the
    /// next key to match by itself, and the pause counts from the last miss.
    #[test]
    fn a_miss_keeps_the_prefix_until_the_pause_exceeds_one_second() {
        let names = [Some("Atlas")];
        let mut typed = Typeahead::default();
        let second = Duration::from_secs(1);
        assert_eq!(typed.advance("x", UNIX_EPOCH, None, &names), None);
        assert_eq!(typed.advance("a", UNIX_EPOCH + second, None, &names), None);
        assert_eq!(
            typed.advance(
                "a",
                UNIX_EPOCH + second * 2 + Duration::from_millis(1),
                None,
                &names
            ),
            Some(0)
        );
    }

    /// Continuous unmatched typing mustn't grow the saved prefix without bound.
    #[test]
    fn the_longest_candidate_bounds_the_prefix() {
        let mut typed = Typeahead::default();
        for letter in ["x", "y", "z"] {
            assert_eq!(
                typed.advance(letter, UNIX_EPOCH, None, &[Some("a"), Some("ab")]),
                None
            );
        }
        assert_eq!(typed.typed, Some(("xy".into(), UNIX_EPOCH)));
    }
}
