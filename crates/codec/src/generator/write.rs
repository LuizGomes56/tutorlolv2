//! Writing generator bytecode, which needs `std` for `synoptic`'s highlighter

use super::*;
#[allow(unused_imports)]
use crate::prelude::*;
use core::str::FromStr;
use std::{collections::HashMap, sync::LazyLock};
use synoptic::{Highlighter as SynopticHighlighter, TokOpt};

static RUST_HIGHLIGHTER: LazyLock<SynopticHighlighter> = LazyLock::new(|| {
    let mut h = SynopticHighlighter::new(4);

    h.bounded("Comment", r"/\*", r"\*/", false);
    h.keyword("Comment", r"//.*$");
    h.bounded_interp("String", "\"", "\"", "\\{", "\\}", true);
    h.keyword("Lifetime", r"'\w+");

    h.keyword(
        "Keyword",
        r"\b(?:as|async|await|const|crate|dyn|enum|extern|fn|impl|let|mod|move|mut|pub|ref|static|struct|trait|type|unsafe|use|where|Self|self|super)\b",
    );
    h.keyword(
        "Control",
        r"\b(?:break|continue|else|for|if|in|loop|match|return|while|yield)\b",
    );

    h.keyword("Constant", r"::[A-Z_][A-Za-z0-9_]*\b");
    h.keyword("Constant", r"\b[A-Z][A-Z0-9_]*\b");
    h.keyword("Type", r"\b[A-Z][A-Za-z0-9_]*\b");

    h.keyword(
        "Primitive",
        r"\b(?:bool|char|str|usize|isize|u8|u16|u32|u64|u128|i8|i16|i32|i64|i128|f32|f64)\b",
    );
    h.keyword(
        "Number",
        r"\b(?:0x[0-9A-Fa-f_]+|0o[0-7_]+|0b[01_]+|\d[\d_]*(?:\.\d[\d_]*)?(?:[eE][+-]?\d[\d_]*)?)(?:[iu](?:8|16|32|64|128|size)|f(?:32|64))?\b",
    );
    h.keyword("Boolean", r"\b(?:true|false)\b");
    h.keyword("Macro", r"\b[A-Za-z_][A-Za-z0-9_]*!");
    h.keyword("Function", r"\b[a-z_][A-Za-z0-9_]*\s*\(");
    h.keyword("Variable", r"\b[a-z_][A-Za-z0-9_]*\b");

    h
});

type OverrideMap = HashMap<&'static str, Class>;

fn build_override_map(values: &[ClassOverride]) -> OverrideMap {
    let mut result = HashMap::with_capacity(values.len());
    for value in values {
        result.insert(value.text, value.class);
    }
    result
}

impl Class {
    /// The class configured for `text`, keeping string/comment classes untouched.
    fn overridden(self, overrides: &OverrideMap, text: &str) -> Class {
        // Never let an identifier override recolor string/comment contents.
        if matches!(self, Class::String | Class::Comment) {
            self
        } else {
            overrides.get(text).copied().unwrap_or(self)
        }
    }
}

// ============================================================================
// Streaming scanner -- no token/Op IR is created
// ============================================================================

trait ScanSink {
    fn text(&mut self, class: Option<Class>, text: &str) -> Result<(), GeneratorError>;
    fn bracket(&mut self, bracket: u8) -> Result<(), GeneratorError>;
}

fn scan_source(
    source: &str,
    overrides: &OverrideMap,
    sink: &mut impl ScanSink,
) -> Result<(), GeneratorError> {
    // `split('\n')`, unlike `lines()`, preserves whether the source ended with a
    // final newline. Newlines are emitted only between split segments.
    let lines = source.split('\n').map(str::to_owned).collect::<Vec<_>>();

    let mut highlighter = RUST_HIGHLIGHTER.clone();
    highlighter.run(&lines);

    for (line_index, line) in lines.iter().enumerate() {
        for token in highlighter.line(line_index, line) {
            match token {
                TokOpt::Some(text, class_name) => {
                    if let Ok(class) = Class::from_str(&class_name) {
                        scan_styled(&text, class, overrides, sink)?;
                    } else {
                        scan_raw(&text, overrides, sink)?;
                    }
                }
                TokOpt::None(text) => scan_raw(&text, overrides, sink)?,
            }
        }

        if line_index + 1 != lines.len() {
            sink.text(None, "\n")?;
        }
    }

    Ok(())
}

fn scan_styled(
    text: &str,
    class: Class,
    overrides: &OverrideMap,
    sink: &mut impl ScanSink,
) -> Result<(), GeneratorError> {
    if text.is_empty() {
        return Ok(());
    }

    match class {
        // Synoptic function rule includes the opening parenthesis and may include
        // whitespace immediately before it. Preserve every byte while making only
        // the function name part of the Function span.
        Class::Function if text.ends_with('(') => {
            let before_paren = &text[..text.len() - 1];
            let name = before_paren.trim_end_matches([' ', '\t']);
            let spacing = &before_paren[name.len()..];

            if !name.is_empty() {
                sink.text(Some(Class::Function.overridden(overrides, name)), name)?;
            }

            if !spacing.is_empty() {
                sink.text(None, spacing)?;
            }

            sink.bracket(b'(')?;
        }

        // `::Foo` is one synoptic Constant token. Keep the path separator raw.
        Class::Constant if text.starts_with("::") => {
            sink.text(None, "::")?;
            let value = &text[2..];
            if !value.is_empty() {
                sink.text(Some(Class::Constant.overridden(overrides, value)), value)?;
            }
        }

        // Preserve the old interpolation coloring behavior without treating braces
        // inside strings as structural bracket opcodes.
        Class::String => {
            let mut start = 0;
            for (index, ch) in text.char_indices() {
                if ch != '{' && ch != '}' {
                    continue;
                }

                if start != index {
                    sink.text(Some(Class::String), &text[start..index])?;
                }

                let end = index + ch.len_utf8();
                sink.text(Some(Class::Keyword), &text[index..end])?;
                start = end;
            }

            if start != text.len() {
                sink.text(Some(Class::String), &text[start..])?;
            }
        }

        Class::Comment => sink.text(Some(Class::Comment), text)?,

        _ => sink.text(Some(class.overridden(overrides, text)), text)?,
    }

    Ok(())
}

// Longest-first so `..=` is not split as `..` + `=`.
const MULTI_PUNCT: &[&str] = &[
    "<<=", ">>=", "..=", "...", "::", "->", "=>", "&&", "||", "==", "!=", "<=", ">=", "<<", ">>",
    "+=", "-=", "*=", "/=", "%=", "&=", "|=", "^=", "..",
];

fn scan_raw(
    text: &str,
    overrides: &OverrideMap,
    sink: &mut impl ScanSink,
) -> Result<(), GeneratorError> {
    let mut pos = 0;

    while pos < text.len() {
        let rest = &text[pos..];
        let byte = rest.as_bytes()[0];

        if matches!(byte, b'(' | b')' | b'{' | b'}' | b'[' | b']') {
            sink.bracket(byte)?;
            pos += 1;
            continue;
        }

        if byte.is_ascii_whitespace() {
            let start = pos;
            pos += 1;
            while pos < text.len() && text.as_bytes()[pos].is_ascii_whitespace() {
                pos += 1;
            }
            sink.text(None, &text[start..pos])?;
            continue;
        }

        // Split identifiers even if synoptic left them raw. This makes overrides
        // reliable and lets the dictionary discover repeated identifiers itself.
        if byte.is_ascii_alphabetic() || byte == b'_' {
            let start = pos;
            pos += 1;
            while pos < text.len() {
                let b = text.as_bytes()[pos];
                if b.is_ascii_alphanumeric() || b == b'_' {
                    pos += 1;
                } else {
                    break;
                }
            }

            let value = &text[start..pos];
            sink.text(overrides.get(value).copied(), value)?;
            continue;
        }

        if let Some(value) = MULTI_PUNCT
            .iter()
            .copied()
            .find(|value| rest.starts_with(value))
        {
            sink.text(None, value)?;
            pos += value.len();
            continue;
        }

        let ch = rest.chars().next().expect("non-empty remainder");
        let len = ch.len_utf8();
        sink.text(None, &rest[..len])?;
        pos += len;
    }

    Ok(())
}

// ============================================================================
// First pass: corpus frequency table
// ============================================================================

// style 0 = raw; style 1..=16 = Class + 1.
type FrequencyTable = HashMap<u8, HashMap<Box<str>, u32>>;

fn style_id(class: Option<Class>) -> u8 {
    class.map_or(0, |class| class as u8 + 1)
}

struct FrequencySink<'a> {
    values: &'a mut FrequencyTable,
}

impl ScanSink for FrequencySink<'_> {
    fn text(&mut self, class: Option<Class>, text: &str) -> Result<(), GeneratorError> {
        if text.is_empty() {
            return Ok(());
        }

        let style = style_id(class);
        literal_encoded_len(style, text.len())?;

        let values = self.values.entry(style).or_default();

        if let Some(count) = values.get_mut(text) {
            *count = count.saturating_add(1);
        } else {
            values.insert(text.into(), 1);
        }

        Ok(())
    }

    fn bracket(&mut self, _: u8) -> Result<(), GeneratorError> {
        // Brackets already cost one byte and therefore cannot benefit from the atom pool.
        Ok(())
    }
}

// ============================================================================
// Build-time owner database
// ============================================================================

pub struct GeneratorDbBuilder {
    overrides: OverrideMap,
    champions: Vec<Option<String>>,
    items: Vec<Option<String>>,
    runes: Vec<Option<String>>,
    frequency: FrequencyTable,
    source_bytes: usize,
}

impl GeneratorDbBuilder {
    pub fn new(
        champion_count: u16,
        item_count: u16,
        rune_count: u16,
        overrides: &[ClassOverride],
    ) -> Self {
        Self {
            overrides: build_override_map(overrides),
            champions: (0..champion_count).map(|_| None).collect(),
            items: (0..item_count).map(|_| None).collect(),
            runes: (0..rune_count).map(|_| None).collect(),
            frequency: HashMap::new(),
            source_bytes: 0,
        }
    }

    pub fn without_overrides(champion_count: u16, item_count: u16, rune_count: u16) -> Self {
        Self::new(champion_count, item_count, rune_count, &[])
    }

    pub fn push_champion(
        &mut self,
        owner_index: u16,
        source: &str,
    ) -> Result<&mut Self, GeneratorError> {
        self.push(EntityKind::Champion, owner_index, source)
    }

    pub fn push_item(
        &mut self,
        owner_index: u16,
        source: &str,
    ) -> Result<&mut Self, GeneratorError> {
        self.push(EntityKind::Item, owner_index, source)
    }

    pub fn push_rune(
        &mut self,
        owner_index: u16,
        source: &str,
    ) -> Result<&mut Self, GeneratorError> {
        self.push(EntityKind::Rune, owner_index, source)
    }

    /// Inserts the exact build-time source for `(kind, owner_index)`.
    ///
    /// `owner_index` should be the consuming enum's `.index() as u16`.
    /// No generated id is returned or stored.
    pub fn push(
        &mut self,
        kind: EntityKind,
        owner_index: u16,
        source: &str,
    ) -> Result<&mut Self, GeneratorError> {
        let (count, already_present) = match kind {
            EntityKind::Champion => (
                self.champions.len(),
                self.champions
                    .get(owner_index as usize)
                    .is_some_and(Option::is_some),
            ),
            EntityKind::Item => (
                self.items.len(),
                self.items
                    .get(owner_index as usize)
                    .is_some_and(Option::is_some),
            ),
            EntityKind::Rune => (
                self.runes.len(),
                self.runes
                    .get(owner_index as usize)
                    .is_some_and(Option::is_some),
            ),
        };

        if owner_index as usize >= count {
            return Err(GeneratorError::OwnerOutOfRange {
                kind,
                owner: owner_index,
                count: count as u16,
            });
        }

        if already_present {
            return Err(GeneratorError::DuplicateOwner {
                kind,
                owner: owner_index,
            });
        }

        // Pass 1 happens immediately. Only frequency counts and the original String
        // survive; no token stream/IR is retained.
        {
            let mut sink = FrequencySink {
                values: &mut self.frequency,
            };
            scan_source(source, &self.overrides, &mut sink)?;
        }

        self.source_bytes += source.len();

        match kind {
            EntityKind::Champion => self.champions[owner_index as usize] = Some(source.to_owned()),
            EntityKind::Item => self.items[owner_index as usize] = Some(source.to_owned()),
            EntityKind::Rune => self.runes[owner_index as usize] = Some(source.to_owned()),
        }

        Ok(self)
    }

    pub fn finish(self) -> Result<Vec<u8>, GeneratorError> {
        Ok(self.finish_with_stats()?.bytes)
    }

    pub fn finish_with_stats(self) -> Result<GeneratorBuildOutput, GeneratorError> {
        let Self {
            overrides,
            champions,
            items,
            runes,
            frequency,
            source_bytes,
        } = self;

        let champion_count = u16::try_from(champions.len())
            .map_err(|_| GeneratorError::Corrupt("champion owner count overflow"))?;

        let item_count = u16::try_from(items.len())
            .map_err(|_| GeneratorError::Corrupt("item owner count overflow"))?;

        let rune_count = u16::try_from(runes.len())
            .map_err(|_| GeneratorError::Corrupt("rune owner count overflow"))?;

        let champions_present = champions.iter().filter(|v| v.is_some()).count();
        let items_present = items.iter().filter(|v| v.is_some()).count();
        let runes_present = runes.iter().filter(|v| v.is_some()).count();

        let pool = AtomPool::new(frequency)?;

        // Pass 2: rescan exact source and emit final bytecode directly.
        let mut stream_data = Vec::new();
        let champion_index = encode_owner_group(&champions, &overrides, &pool, &mut stream_data)?;
        let item_index = encode_owner_group(&items, &overrides, &pool, &mut stream_data)?;
        let rune_index = encode_owner_group(&runes, &overrides, &pool, &mut stream_data)?;

        if stream_data.len() > u32::MAX as usize {
            return Err(GeneratorError::StreamTooLarge);
        }

        let wide_owner_offsets = stream_data.len() > u16::MAX as usize;
        let owner_offset_width = if wide_owner_offsets { 4 } else { 2 };

        let mut dictionary_data = Vec::new();
        let mut atom_offsets = Vec::with_capacity(pool.values.len() + 1);

        for atom in &pool.values {
            if dictionary_data.len() > u16::MAX as usize {
                return Err(GeneratorError::DictionaryTooLarge);
            }

            atom_offsets.push(dictionary_data.len() as u16);
            dictionary_data.push(atom.style);
            dictionary_data.extend_from_slice(atom.text.as_bytes());
        }

        if dictionary_data.len() > u16::MAX as usize {
            return Err(GeneratorError::DictionaryTooLarge);
        }

        atom_offsets.push(dictionary_data.len() as u16);

        let atom_count =
            u16::try_from(pool.values.len()).map_err(|_| GeneratorError::TooManyAtoms)?;

        let champion_present_u16 = u16::try_from(champions_present)
            .map_err(|_| GeneratorError::Corrupt("champion present count overflow"))?;

        let item_present_u16 = u16::try_from(items_present)
            .map_err(|_| GeneratorError::Corrupt("item present count overflow"))?;

        let rune_present_u16 = u16::try_from(runes_present)
            .map_err(|_| GeneratorError::Corrupt("rune present count overflow"))?;

        let presence_bytes =
            champion_index.presence.len() + item_index.presence.len() + rune_index.presence.len();

        let offset_count =
            champion_index.offsets.len() + item_index.offsets.len() + rune_index.offsets.len();

        let offset_bytes = offset_count * owner_offset_width;
        let index_bytes = presence_bytes + offset_bytes;
        let dictionary_bytes = atom_offsets.len() * 2 + dictionary_data.len();

        let mut writer = BinWriter::with_capacity(
            HEADER_LEN + dictionary_bytes + index_bytes + stream_data.len(),
        );

        writer
            .bytes(&GENERATOR_MAGIC)
            .u8(GENERATOR_VERSION)
            .u8(if wide_owner_offsets {
                FLAG_WIDE_OWNER_OFFSETS
            } else {
                0
            })
            .u16(HEADER_LEN as u16)
            .u16(champion_count)
            .u16(item_count)
            .u16(rune_count)
            .u16(atom_count)
            .u8(pool.direct_count as u8)
            .u8(0)
            .u16(dictionary_data.len() as u16)
            .u32(stream_data.len() as u32)
            .u16(champion_present_u16)
            .u16(item_present_u16)
            .u16(rune_present_u16)
            .u16(0);

        debug_assert_eq!(writer.len(), HEADER_LEN);

        for offset in atom_offsets {
            writer.u16(offset);
        }

        writer.bytes(&dictionary_data);
        writer
            .bytes(&champion_index.presence)
            .bytes(&item_index.presence)
            .bytes(&rune_index.presence);

        writer.owner_offsets(&champion_index.offsets, wide_owner_offsets);
        writer.owner_offsets(&item_index.offsets, wide_owner_offsets);
        writer.owner_offsets(&rune_index.offsets, wide_owner_offsets);
        writer.bytes(&stream_data);

        let bytes = writer.finish();
        let stats = GeneratorStats {
            champions_present,
            items_present,
            runes_present,
            source_bytes,
            direct_atoms: pool.direct_count,
            extended_atoms: pool.values.len() - pool.direct_count,
            dictionary_bytes,
            presence_bytes,
            offset_bytes,
            index_bytes,
            stream_bytes: stream_data.len(),
            total_bytes: bytes.len(),
            wide_owner_offsets,
        };

        Ok(GeneratorBuildOutput { bytes, stats })
    }
}

// ============================================================================
// Atom dictionary
// ============================================================================

#[derive(Debug, Clone)]
struct Atom {
    style: u8,
    text: Box<str>,
}

#[derive(Debug)]
struct AtomCandidate {
    atom: Atom,
    count: u32,
    direct_saving: i128,
    extended_saving: i128,
}

impl AtomCandidate {
    fn new(atom: Atom, count: u32) -> Result<Self, GeneratorError> {
        let literal = literal_encoded_len(atom.style, atom.text.len())? as i128;
        // One u16 offset entry + one style byte + text bytes.
        let dictionary = (2 + 1 + atom.text.len()) as i128;
        let count_i = count as i128;

        Ok(Self {
            direct_saving: count_i * (literal - 1) - dictionary,
            extended_saving: count_i * (literal - 3) - dictionary,
            atom,
            count,
        })
    }
}

struct AtomPool {
    values: Vec<Atom>,
    ids: HashMap<u8, HashMap<Box<str>, u16>>,
    direct_count: usize,
}

impl AtomPool {
    fn new(frequency: FrequencyTable) -> Result<Self, GeneratorError> {
        let mut candidates = Vec::new();

        for (style, values) in frequency {
            for (text, count) in values {
                if count < 2 {
                    continue;
                }

                // The dictionary uses u16 byte offsets. Large literals remain inline.
                if 1 + text.len() > u16::MAX as usize {
                    continue;
                }

                let candidate = AtomCandidate::new(Atom { style, text }, count)?;

                if candidate.direct_saving > 0 || candidate.extended_saving > 0 {
                    candidates.push(candidate);
                }
            }
        }

        candidates.sort_by(|a, b| {
            b.direct_saving
                .cmp(&a.direct_saving)
                .then_with(|| b.count.cmp(&a.count))
                .then_with(|| a.atom.style.cmp(&b.atom.style))
                .then_with(|| a.atom.text.cmp(&b.atom.text))
        });

        let direct_take = candidates
            .iter()
            .take(DIRECT_ATOM_LIMIT)
            .take_while(|candidate| candidate.direct_saving > 0)
            .count();

        let direct_candidates = candidates.drain(..direct_take).collect::<Vec<_>>();

        candidates.retain(|candidate| candidate.extended_saving > 0);
        candidates.sort_by(|a, b| {
            b.extended_saving
                .cmp(&a.extended_saving)
                .then_with(|| b.count.cmp(&a.count))
                .then_with(|| a.atom.style.cmp(&b.atom.style))
                .then_with(|| a.atom.text.cmp(&b.atom.text))
        });

        let mut values = Vec::new();
        let mut dictionary_len = 0usize;

        for candidate in direct_candidates {
            let len = 1 + candidate.atom.text.len();
            if dictionary_len + len <= u16::MAX as usize {
                dictionary_len += len;
                values.push(candidate.atom);
            }
        }

        let direct_count = values.len();

        for candidate in candidates {
            if values.len() >= u16::MAX as usize {
                break;
            }

            let len = 1 + candidate.atom.text.len();
            if dictionary_len + len <= u16::MAX as usize {
                dictionary_len += len;
                values.push(candidate.atom);
            }
        }

        let mut ids = HashMap::<u8, HashMap<Box<str>, u16>>::new();

        for (index, atom) in values.iter().enumerate() {
            ids.entry(atom.style)
                .or_default()
                .insert(atom.text.clone(), index as u16);
        }

        Ok(Self {
            values,
            ids,
            direct_count,
        })
    }

    fn id(&self, style: u8, text: &str) -> Option<u16> {
        self.ids.get(&style)?.get(text).copied()
    }

    fn encode(
        &self,
        class: Option<Class>,
        text: &str,
        out: &mut Vec<u8>,
    ) -> Result<(), GeneratorError> {
        let style = style_id(class);

        if let Some(id) = self.id(style, text) {
            if (id as usize) < self.direct_count {
                out.push(id as u8);
            } else {
                out.push(OP_ATOM_U16);
                out.extend_from_slice(&id.to_le_bytes());
            }
            return Ok(());
        }

        encode_literal(class, text, out)
    }
}

struct EncoderSink<'a> {
    pool: &'a AtomPool,
    out: &'a mut Vec<u8>,
}

impl ScanSink for EncoderSink<'_> {
    fn text(&mut self, class: Option<Class>, text: &str) -> Result<(), GeneratorError> {
        if text.is_empty() {
            return Ok(());
        }

        self.pool.encode(class, text, self.out)
    }

    fn bracket(&mut self, bracket: u8) -> Result<(), GeneratorError> {
        let opcode = match bracket {
            b'(' => OP_LPAREN,
            b')' => OP_RPAREN,
            b'{' => OP_LCURLY,
            b'}' => OP_RCURLY,
            b'[' => OP_LBRACKET,
            b']' => OP_RBRACKET,
            _ => {
                return Err(GeneratorError::Corrupt(
                    "invalid bracket emitted by scanner",
                ));
            }
        };
        self.out.push(opcode);
        Ok(())
    }
}

fn literal_encoded_len(style: u8, len: usize) -> Result<usize, GeneratorError> {
    if len > u16::MAX as usize {
        return Err(GeneratorError::TokenTooLong(len));
    }

    Ok(match (style == 0, len <= u8::MAX as usize) {
        (_, true) => 2 + len,
        (true, false) => 3 + len,
        (false, false) => 4 + len,
    })
}

fn encode_literal(
    class: Option<Class>,
    text: &str,
    out: &mut Vec<u8>,
) -> Result<(), GeneratorError> {
    let len = text.len();
    literal_encoded_len(style_id(class), len)?;

    match class {
        None if len <= u8::MAX as usize => {
            out.push(OP_RAW_U8);
            out.push(len as u8);
        }
        None => {
            out.push(OP_RAW_U16);
            out.extend_from_slice(&(len as u16).to_le_bytes());
        }
        Some(class) if len <= u8::MAX as usize => {
            out.push(OP_SPAN_U8_BASE + class as u8);
            out.push(len as u8);
        }
        Some(class) => {
            out.push(OP_SPAN_U16);
            out.push(class as u8);
            out.extend_from_slice(&(len as u16).to_le_bytes());
        }
    }

    out.extend_from_slice(text.as_bytes());
    Ok(())
}

// ============================================================================
// Sparse owner index: bitmap + offsets only for present owners
// ============================================================================

struct PackedOwners {
    presence: Vec<u8>,
    offsets: Vec<u32>,
}

fn encode_owner_group(
    values: &[Option<String>],
    overrides: &OverrideMap,
    pool: &AtomPool,
    stream: &mut Vec<u8>,
) -> Result<PackedOwners, GeneratorError> {
    let mut presence = vec![0u8; bitmap_len(values.len())];
    let present = values.iter().filter(|value| value.is_some()).count();
    let mut offsets = Vec::with_capacity(present + 1);

    for (owner, source) in values.iter().enumerate() {
        let Some(source) = source else {
            continue;
        };

        bitmap_set(&mut presence, owner);
        offsets.push(stream_offset(stream.len())?);

        let mut sink = EncoderSink { pool, out: stream };
        scan_source(source, overrides, &mut sink)?;
    }

    offsets.push(stream_offset(stream.len())?);

    Ok(PackedOwners { presence, offsets })
}

fn stream_offset(len: usize) -> Result<u32, GeneratorError> {
    u32::try_from(len).map_err(|_| GeneratorError::StreamTooLarge)
}

struct BinWriter {
    bytes: Vec<u8>,
}

impl BinWriter {
    fn owner_offsets(&mut self, offsets: &[u32], wide: bool) {
        if wide {
            for &offset in offsets {
                self.u32(offset);
            }
        } else {
            for &offset in offsets {
                debug_assert!(offset <= u16::MAX as u32);
                self.u16(offset as u16);
            }
        }
    }

    fn with_capacity(capacity: usize) -> Self {
        Self {
            bytes: Vec::with_capacity(capacity),
        }
    }

    fn len(&self) -> usize {
        self.bytes.len()
    }

    fn u8(&mut self, value: u8) -> &mut Self {
        self.bytes.push(value);
        self
    }

    fn u16(&mut self, value: u16) -> &mut Self {
        self.bytes.extend_from_slice(&value.to_le_bytes());
        self
    }

    fn u32(&mut self, value: u32) -> &mut Self {
        self.bytes.extend_from_slice(&value.to_le_bytes());
        self
    }

    fn bytes(&mut self, value: &[u8]) -> &mut Self {
        self.bytes.extend_from_slice(value);
        self
    }

    fn finish(self) -> Vec<u8> {
        self.bytes
    }
}

const fn bitmap_set(bitmap: &mut [u8], index: usize) {
    bitmap[index >> 3] |= 1u8 << (index & 7);
}
