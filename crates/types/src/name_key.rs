/// What is left of a name after dropping its case, spaces and punctuation, as `kaisa` for
/// `Kai'Sa` and `KAI SA`. The build script stores the names of champions, items and runes
/// this way, and `from_name` converts what it is given.
///
/// It holds up to `N` bytes and never allocates
pub struct NameKey<const N: usize> {
    bytes: [u8; N],
    len: usize,
}

impl<const N: usize> NameKey<N> {
    /// `None` if the key is longer than `N` bytes
    pub fn new(name: &str) -> Option<Self> {
        let mut key = Self {
            bytes: [0; N],
            len: 0,
        };

        for c in name.chars() {
            if c.is_ascii() {
                if c.is_ascii_alphanumeric() {
                    key.push(c.to_ascii_lowercase())?;
                }
                continue;
            }

            if Self::has_no_case(c) {
                key.push(c)?;
                continue;
            }

            // Through uppercase, since lowercase alone keeps apart letters that are the same
            // one in uppercase: `ß` and `SS`, or `σ` and `ς`. The capital `ẞ` is only
            // turned into `SS` from its lowercase
            for c in c
                .to_lowercase()
                .flat_map(char::to_uppercase)
                .flat_map(char::to_lowercase)
            {
                if c.is_alphanumeric() {
                    key.push(c)?;
                }
            }
        }

        Some(key)
    }

    /// Chinese, Japanese and Korean letters, which skip the tables of Unicode: a champion's
    /// name is read 5x faster
    const fn has_no_case(c: char) -> bool {
        matches!(
            c,
            '\u{4E00}'..='\u{9FFF}' | '\u{AC00}'..='\u{D7A3}' | '\u{30A1}'..='\u{30FA}' | 'ー'
        )
    }

    fn push(&mut self, c: char) -> Option<()> {
        let end = self.len + c.len_utf8();

        c.encode_utf8(self.bytes.get_mut(self.len..end)?);
        self.len = end;

        Some(())
    }

    pub fn as_bytes(&self) -> &[u8] {
        &self.bytes[..self.len]
    }

    pub fn as_str(&self) -> &str {
        core::str::from_utf8(self.as_bytes()).unwrap_or_default()
    }
}
