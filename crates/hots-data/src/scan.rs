//! A cursor over text, shared by the hand-written parsers of the game's small languages.

/// A position in a text, moved forward as it is read. Every slice it hands out borrows
/// the text, not the cursor.
pub(crate) struct Cursor<'a> {
    text: &'a str,
    pos: usize,
}

impl<'a> Cursor<'a> {
    pub(crate) fn new(text: &'a str) -> Self {
        Self { text, pos: 0 }
    }

    /// The byte offset of the next character.
    pub(crate) fn pos(&self) -> usize {
        self.pos
    }

    /// What is left to read.
    pub(crate) fn rest(&self) -> &'a str {
        self.text.get(self.pos..).unwrap_or_default()
    }

    pub(crate) fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    /// Reads the next character.
    pub(crate) fn bump(&mut self) -> Option<char> {
        let next = self.peek()?;
        self.pos += next.len_utf8();
        Some(next)
    }

    /// Reads `prefix` if the rest starts with it.
    pub(crate) fn eat(&mut self, prefix: &str) -> bool {
        let found = self.rest().starts_with(prefix);
        if found {
            self.pos += prefix.len();
        }
        found
    }

    /// Reads characters while `keep` accepts them.
    pub(crate) fn take_while(&mut self, keep: impl Fn(char) -> bool) -> &'a str {
        let rest = self.rest();
        let taken = rest
            .get(..rest.find(|c| !keep(c)).unwrap_or(rest.len()))
            .unwrap_or_default();
        self.pos += taken.len();
        taken
    }

    /// Reads up to and including `end`; to the end of the text when there is none.
    pub(crate) fn skip_past(&mut self, end: char) {
        self.take_while(|c| c != end);
        self.bump();
    }

    pub(crate) fn skip_space(&mut self) {
        self.take_while(char::is_whitespace);
    }

    /// What was read since `start`.
    pub(crate) fn since(&self, start: usize) -> &'a str {
        self.text.get(start..self.pos).unwrap_or_default()
    }

    /// Reads `'…'` or `"…"` and gives what is between the quotes; `None`, having read
    /// nothing, when no quote opens here or none closes it.
    pub(crate) fn quoted(&mut self) -> Option<&'a str> {
        let quote = self.peek().filter(|&c| c == '\'' || c == '"')?;
        let inner = self.rest().get(1..)?;
        let value = inner.get(..inner.find(quote)?)?;
        self.pos += value.len() + 2;
        Some(value)
    }
}
