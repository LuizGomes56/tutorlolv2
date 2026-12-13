//! Compact lossless codec for highlighted Generator source blocks.
//!
//! This module intentionally does not parse Rust semantically. At build time it:
//! - receives the exact rustfmt-produced `&str`;
//! - classifies lexical ranges with `synoptic`;
//! - applies caller-provided class overrides;
//! - counts repeated `(class, text)` atoms globally;
//! - rescans the original build-time strings and writes compact bytecode.
//!
//! No `Vec<Op>`, AST, `GeneratorId`, or source text exists at runtime.
//!
//! Runtime lookup is `(EntityKind, owner_index)`, where `owner_index` is the
//! discriminant/index of `ChampionId`, `ItemId`, or `RuneId` in the consuming
//! crate. Missing owners cost one bit in the presence bitmap and no stream bytes.

use crate::common::const_try;
#[allow(unused_imports)]
use crate::prelude::*;
use crate::{
    common::EntityKind,
    markup::{Html, Markup},
    render::Class,
};
use core::{fmt, str};

#[cfg(feature = "build")]
mod write;
#[cfg(feature = "build")]
pub use write::GeneratorDbBuilder;

pub const GENERATOR_MAGIC: [u8; 4] = *b"GBC1";
pub const GENERATOR_VERSION: u8 = 2;

// Header:
//  0..4   magic
//  4      version
//  5      flags
//  6..8   header len
//  8..10  champion owner count
// 10..12  item owner count
// 12..14  rune owner count
// 14..16  atom count
// 16      direct atom count
// 17      reserved
// 18..20  dictionary data len
// 20..24  stream data len
// 24..26  champion present count
// 26..28  item present count
// 28..30  rune present count
// 30..32  reserved
const HEADER_LEN: usize = 32;
const FLAG_WIDE_OWNER_OFFSETS: u8 = 1 << 0;

// 0x00..=0xdf are one-byte direct dictionary atom ids.
const DIRECT_ATOM_LIMIT: usize = 0xe0;

const OP_ATOM_U16: u8 = 0xe0;
const OP_RAW_U8: u8 = 0xe1;
const OP_RAW_U16: u8 = 0xe2;

// 0xe3..=0xf2 encode Class 0..=15 directly in the opcode.
const OP_SPAN_U8_BASE: u8 = 0xe3;
const OP_SPAN_U8_LAST: u8 = OP_SPAN_U8_BASE + 15;
const OP_SPAN_U16: u8 = 0xf3;

// Bracket classes are reconstructed from nesting depth at runtime.
const OP_LPAREN: u8 = 0xf4;
const OP_RPAREN: u8 = 0xf5;
const OP_LCURLY: u8 = 0xf6;
const OP_RCURLY: u8 = 0xf7;
const OP_LBRACKET: u8 = 0xf8;
const OP_RBRACKET: u8 = 0xf9;

const MAX_CLASS: u8 = Class::Bracket3 as u8;

// ============================================================================
// Public build-time API
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClassOverride {
    pub text: &'static str,
    pub class: Class,
}

impl ClassOverride {
    pub const fn new(text: &'static str, class: Class) -> Self {
        Self { text, class }
    }
}

#[derive(Debug)]
pub enum GeneratorError {
    OwnerOutOfRange {
        kind: EntityKind,
        owner: u16,
        count: u16,
    },
    DuplicateOwner {
        kind: EntityKind,
        owner: u16,
    },
    TokenTooLong(usize),
    TooManyAtoms,
    DictionaryTooLarge,
    StreamTooLarge,
    Corrupt(&'static str),
    Utf8(str::Utf8Error),
}

impl fmt::Display for GeneratorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OwnerOutOfRange { kind, owner, count } => {
                write!(
                    f,
                    "{kind:?} owner {owner} is outside table of {count} owners"
                )
            }
            Self::DuplicateOwner { kind, owner } => {
                write!(f, "{kind:?} owner {owner} was inserted twice")
            }
            Self::TokenTooLong(len) => write!(f, "generator token is too long ({len} bytes)"),
            Self::TooManyAtoms => write!(f, "generator dictionary exceeds u16::MAX atoms"),
            Self::DictionaryTooLarge => {
                write!(f, "generator dictionary data exceeds u16::MAX bytes")
            }
            Self::StreamTooLarge => write!(f, "generator stream data exceeds u32::MAX bytes"),
            Self::Corrupt(message) => write!(f, "corrupt generator database: {message}"),
            Self::Utf8(error) => write!(f, "generator database contains invalid utf-8: {error}"),
        }
    }
}

impl core::error::Error for GeneratorError {}

impl From<str::Utf8Error> for GeneratorError {
    fn from(value: str::Utf8Error) -> Self {
        Self::Utf8(value)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct GeneratorStats {
    pub champions_present: usize,
    pub items_present: usize,
    pub runes_present: usize,
    pub source_bytes: usize,
    pub direct_atoms: usize,
    pub extended_atoms: usize,
    pub dictionary_bytes: usize,
    pub presence_bytes: usize,
    pub offset_bytes: usize,
    pub index_bytes: usize,
    pub stream_bytes: usize,
    pub total_bytes: usize,
    pub wide_owner_offsets: bool,
}

pub struct GeneratorBuildOutput {
    pub bytes: Vec<u8>,
    pub stats: GeneratorStats,
}

// ============================================================================
// Generic lexical highlighter
// ============================================================================

const fn bitmap_len(count: usize) -> usize {
    count.div_ceil(8)
}

const fn bitmap_get(bitmap: &[u8], index: usize) -> bool {
    bitmap[index >> 3] & (1u8 << (index & 7)) != 0
}

/// Number of present owners with logical index strictly less than `index`.
const fn bitmap_rank(bitmap: &[u8], index: usize) -> usize {
    let full_bytes = index >> 3;
    let remaining = index & 7;

    let mut rank = 0;
    let mut i = 0;

    while i < full_bytes {
        rank += bitmap[i].count_ones() as usize;
        i += 1;
    }

    if remaining != 0 {
        let mask = ((1u16 << remaining) - 1) as u8;
        rank += (bitmap[full_bytes] & mask).count_ones() as usize;
    }

    rank
}

// ============================================================================
// Zero-copy runtime database
// ============================================================================

#[derive(Debug, Clone, Copy)]
struct OwnerTableLayout {
    count: u16,
    present: u16,
    presence: usize,
    offsets: usize,
}

#[derive(Debug, Clone, Copy)]
struct GeneratorLayout {
    atom_offsets: usize,
    atom_data: usize,
    champion: OwnerTableLayout,
    item: OwnerTableLayout,
    rune: OwnerTableLayout,
    stream_data: usize,
    owner_offset_width: usize,
}

/// Zero-copy runtime view over `generator.bin`.
#[derive(Clone, Copy)]
pub struct GeneratorDb<'a> {
    bytes: &'a [u8],
    atoms: u16,
    direct_atoms: u8,
    dictionary_data_len: u16,
    stream_data_len: u32,
    layout: GeneratorLayout,
}

impl<'a> GeneratorDb<'a> {
    pub const fn new(bytes: &'a [u8]) -> Result<Self, GeneratorError> {
        Self::parse(bytes)
    }

    pub const fn parse(bytes: &'a [u8]) -> Result<Self, GeneratorError> {
        if bytes.len() < HEADER_LEN {
            return Err(GeneratorError::Corrupt("buffer is shorter than header"));
        }

        if bytes[0] != GENERATOR_MAGIC[0]
            || bytes[1] != GENERATOR_MAGIC[1]
            || bytes[2] != GENERATOR_MAGIC[2]
            || bytes[3] != GENERATOR_MAGIC[3]
        {
            return Err(GeneratorError::Corrupt("bad generator magic"));
        }

        if bytes[4] != GENERATOR_VERSION {
            return Err(GeneratorError::Corrupt("unsupported generator version"));
        }

        let flags = bytes[5];

        if flags & !FLAG_WIDE_OWNER_OFFSETS != 0 {
            return Err(GeneratorError::Corrupt("unknown generator flags"));
        }

        let header_len = const_try!(read_u16_at(bytes, 6)) as usize;

        if header_len != HEADER_LEN {
            return Err(GeneratorError::Corrupt(
                "unexpected generator header length",
            ));
        }

        let champion_count = const_try!(read_u16_at(bytes, 8));
        let item_count = const_try!(read_u16_at(bytes, 10));
        let rune_count = const_try!(read_u16_at(bytes, 12));
        let atoms = const_try!(read_u16_at(bytes, 14));
        let direct_atoms = bytes[16];
        let dictionary_data_len = const_try!(read_u16_at(bytes, 18));
        let stream_data_len = const_try!(read_u32_at(bytes, 20));
        let champion_present = const_try!(read_u16_at(bytes, 24));
        let item_present = const_try!(read_u16_at(bytes, 26));
        let rune_present = const_try!(read_u16_at(bytes, 28));

        if direct_atoms as usize > DIRECT_ATOM_LIMIT || direct_atoms as u16 > atoms {
            return Err(GeneratorError::Corrupt("invalid direct atom count"));
        }

        if champion_present > champion_count
            || item_present > item_count
            || rune_present > rune_count
        {
            return Err(GeneratorError::Corrupt(
                "present owner count exceeds owner count",
            ));
        }

        let owner_offset_width = if flags & FLAG_WIDE_OWNER_OFFSETS != 0 {
            4
        } else {
            2
        };

        let atom_offsets = HEADER_LEN;
        let atom_data = const_try!(checked_add(
            atom_offsets,
            const_try!(checked_mul(atoms as usize + 1, 2))
        ));

        let champion_presence = const_try!(checked_add(atom_data, dictionary_data_len as usize));
        let item_presence = const_try!(checked_add(
            champion_presence,
            bitmap_len(champion_count as usize)
        ));

        let rune_presence = const_try!(checked_add(item_presence, bitmap_len(item_count as usize)));
        let champion_offsets =
            const_try!(checked_add(rune_presence, bitmap_len(rune_count as usize)));

        let item_offsets = const_try!(checked_add(
            champion_offsets,
            const_try!(checked_mul(
                champion_present as usize + 1,
                owner_offset_width
            )),
        ));

        let rune_offsets = const_try!(checked_add(
            item_offsets,
            const_try!(checked_mul(item_present as usize + 1, owner_offset_width)),
        ));

        let stream_data = const_try!(checked_add(
            rune_offsets,
            const_try!(checked_mul(rune_present as usize + 1, owner_offset_width)),
        ));

        let end = const_try!(checked_add(stream_data, stream_data_len as usize));

        if end != bytes.len() {
            return Err(GeneratorError::Corrupt(
                "generator section layout does not match buffer length",
            ));
        }

        let db = Self {
            bytes,
            atoms,
            direct_atoms,
            dictionary_data_len,
            stream_data_len,
            layout: GeneratorLayout {
                atom_offsets,
                atom_data,
                champion: OwnerTableLayout {
                    count: champion_count,
                    present: champion_present,
                    presence: champion_presence,
                    offsets: champion_offsets,
                },
                item: OwnerTableLayout {
                    count: item_count,
                    present: item_present,
                    presence: item_presence,
                    offsets: item_offsets,
                },
                rune: OwnerTableLayout {
                    count: rune_count,
                    present: rune_present,
                    presence: rune_presence,
                    offsets: rune_offsets,
                },
                stream_data,
                owner_offset_width,
            },
        };

        const_try!(db.validate());
        Ok(db)
    }

    pub const fn champion_count(&self) -> u16 {
        self.layout.champion.count
    }

    pub const fn item_count(&self) -> u16 {
        self.layout.item.count
    }

    pub const fn rune_count(&self) -> u16 {
        self.layout.rune.count
    }

    pub const fn atom_count(&self) -> u16 {
        self.atoms
    }

    pub const fn direct_atom_count(&self) -> u8 {
        self.direct_atoms
    }

    pub const fn has_generator(
        &self,
        kind: EntityKind,
        owner_index: u16,
    ) -> Result<bool, GeneratorError> {
        let table = self.owner_table(kind);
        const_try!(self.validate_owner_index(kind, table, owner_index));
        let bitmap = const_try!(self.owner_bitmap(table));
        Ok(bitmap_get(bitmap, owner_index as usize))
    }

    pub const fn entity_bytes(
        &self,
        kind: EntityKind,
        owner_index: u16,
    ) -> Result<Option<&'a [u8]>, GeneratorError> {
        let table = self.owner_table(kind);
        const_try!(self.validate_owner_index(kind, table, owner_index));

        let bitmap = const_try!(self.owner_bitmap(table));
        if !bitmap_get(bitmap, owner_index as usize) {
            return Ok(None);
        }

        let ordinal = bitmap_rank(bitmap, owner_index as usize);
        if ordinal >= table.present as usize {
            return Err(GeneratorError::Corrupt(
                "owner bitmap rank exceeds present count",
            ));
        }

        let start = const_try!(self.owner_offset(table, ordinal)) as usize;
        let end = const_try!(self.owner_offset(table, ordinal + 1)) as usize;

        if end < start || end > self.stream_data_len as usize {
            return Err(GeneratorError::Corrupt("bad generator owner byte range"));
        }

        let absolute_start = const_try!(checked_add(self.layout.stream_data, start));
        let absolute_end = const_try!(checked_add(self.layout.stream_data, end));
        if absolute_end > self.bytes.len() {
            return Err(GeneratorError::Corrupt(
                "generator owner slice out of bounds",
            ));
        }
        Ok(Some(
            self.bytes
                .split_at(absolute_start)
                .1
                .split_at(end - start)
                .0,
        ))
    }

    pub fn render_plain(
        &self,
        kind: EntityKind,
        owner_index: u16,
    ) -> Result<Option<String>, GeneratorError> {
        let Some(bytes) = self.entity_bytes(kind, owner_index)? else {
            return Ok(None);
        };

        let mut emit = |out: &mut String, _class: Option<Class>, text: &str| out.push_str(text);

        self.render_with(bytes, &mut emit).map(Some)
    }

    pub fn render_html(
        &self,
        kind: EntityKind,
        owner_index: u16,
    ) -> Result<Option<String>, GeneratorError> {
        self.render_markup::<Html>(kind, owner_index)
            .map(|html| html.map(Html::into_string))
    }

    /// Renders a generator into any [`Markup`], such as [`Html`] or [`crate::Spans`].
    pub fn render_markup<M: Markup>(
        &self,
        kind: EntityKind,
        owner_index: u16,
    ) -> Result<Option<M>, GeneratorError> {
        let Some(bytes) = self.entity_bytes(kind, owner_index)? else {
            return Ok(None);
        };

        let mut markup = M::default();
        // The renderer threads a `String` through; this sink ignores it and writes `markup`.
        let mut emit = |_: &mut String, class: Option<Class>, text: &str| markup.push(class, text);

        self.render_with(bytes, &mut emit)?;

        Ok(Some(markup))
    }

    fn render_with(
        &self,
        bytes: &[u8],
        emit: &mut dyn FnMut(&mut String, Option<Class>, &str),
    ) -> Result<String, GeneratorError> {
        let mut renderer = GeneratorRenderer {
            db: self,
            emit,
            bracket_stack: Vec::new(),
        };
        let mut cursor = GeneratorCursor::new(bytes);
        let mut out = String::new();

        renderer.render(&mut cursor, &mut out)?;

        if !cursor.is_eof() {
            return Err(GeneratorError::Corrupt(
                "generator owner has trailing bytes",
            ));
        }

        // Do not require balanced brackets. The codec is lexical/display-only and
        // intentionally accepts arbitrary text, just like the old libfmt path.
        Ok(out)
    }

    const fn owner_table(&self, kind: EntityKind) -> OwnerTableLayout {
        match kind {
            EntityKind::Champion => self.layout.champion,
            EntityKind::Item => self.layout.item,
            EntityKind::Rune => self.layout.rune,
        }
    }

    const fn validate_owner_index(
        &self,
        kind: EntityKind,
        table: OwnerTableLayout,
        owner_index: u16,
    ) -> Result<(), GeneratorError> {
        if owner_index >= table.count {
            return Err(GeneratorError::OwnerOutOfRange {
                kind,
                owner: owner_index,
                count: table.count,
            });
        }
        Ok(())
    }

    const fn owner_bitmap(&self, table: OwnerTableLayout) -> Result<&'a [u8], GeneratorError> {
        let len = bitmap_len(table.count as usize);
        let end = const_try!(checked_add(table.presence, len));
        if end > self.bytes.len() {
            return Err(GeneratorError::Corrupt(
                "owner presence bitmap out of bounds",
            ));
        }
        Ok(self.bytes.split_at(table.presence).1.split_at(len).0)
    }

    const fn owner_offset(
        &self,
        table: OwnerTableLayout,
        ordinal: usize,
    ) -> Result<u32, GeneratorError> {
        if ordinal > table.present as usize {
            return Err(GeneratorError::Corrupt("owner offset ordinal out of range"));
        }

        let relative = match ordinal.checked_mul(self.layout.owner_offset_width) {
            Some(value) => value,
            None => {
                return Err(GeneratorError::Corrupt(
                    "owner offset multiplication overflow",
                ));
            }
        };
        let pos = match table.offsets.checked_add(relative) {
            Some(value) => value,
            None => return Err(GeneratorError::Corrupt("owner offset overflow")),
        };

        if self.layout.owner_offset_width == 2 {
            Ok(const_try!(read_u16_at(self.bytes, pos)) as u32)
        } else {
            read_u32_at(self.bytes, pos)
        }
    }

    fn atom(&self, id: u16) -> Result<AtomView<'a>, GeneratorError> {
        if id >= self.atoms {
            return Err(GeneratorError::Corrupt("atom id out of range"));
        }

        let start = self.atom_offset(id)? as usize;
        let end = self.atom_offset(id + 1)? as usize;
        if end <= start || end > self.dictionary_data_len as usize {
            return Err(GeneratorError::Corrupt("bad atom range"));
        }

        let entry = self
            .bytes
            .get(self.layout.atom_data + start..self.layout.atom_data + end)
            .ok_or(GeneratorError::Corrupt("atom slice out of bounds"))?;

        let style = entry[0];
        let class = match style {
            0 => None,
            1..=16 => Some(class_from_u8(style - 1)?),
            _ => return Err(GeneratorError::Corrupt("invalid atom style")),
        };
        let text = str::from_utf8(&entry[1..])?;

        Ok(AtomView { class, text })
    }

    const fn atom_offset(&self, index: u16) -> Result<u16, GeneratorError> {
        read_u16_at(self.bytes, self.layout.atom_offsets + index as usize * 2)
    }

    const fn validate(&self) -> Result<(), GeneratorError> {
        const_try!(self.validate_atom_offsets());
        const_try!(self.validate_owner_table(self.layout.champion));
        const_try!(self.validate_owner_table(self.layout.item));
        const_try!(self.validate_owner_table(self.layout.rune));

        let champion_first = const_try!(self.owner_offset(self.layout.champion, 0));
        let champion_last = const_try!(
            self.owner_offset(self.layout.champion, self.layout.champion.present as usize)
        );

        let item_first = const_try!(self.owner_offset(self.layout.item, 0));
        let item_last =
            const_try!(self.owner_offset(self.layout.item, self.layout.item.present as usize));

        let rune_first = const_try!(self.owner_offset(self.layout.rune, 0));
        let rune_last =
            const_try!(self.owner_offset(self.layout.rune, self.layout.rune.present as usize));

        if champion_first != 0
            || champion_last != item_first
            || item_last != rune_first
            || rune_last != self.stream_data_len
        {
            return Err(GeneratorError::Corrupt(
                "owner offset groups do not cover stream contiguously",
            ));
        }

        Ok(())
    }

    const fn validate_atom_offsets(&self) -> Result<(), GeneratorError> {
        let mut last = 0u16;
        let mut index = 0usize;

        while index <= self.atoms as usize {
            let offset = const_try!(self.atom_offset(index as u16));

            if offset < last || offset > self.dictionary_data_len {
                return Err(GeneratorError::Corrupt("non-monotonic atom offsets"));
            }
            last = offset;
            index += 1;
        }

        if last != self.dictionary_data_len {
            return Err(GeneratorError::Corrupt(
                "atom offsets do not end at dictionary end",
            ));
        }

        Ok(())
    }

    const fn validate_owner_table(&self, table: OwnerTableLayout) -> Result<(), GeneratorError> {
        let bitmap = const_try!(self.owner_bitmap(table));
        let mut actual_present = 0;
        let mut index = 0;

        while index < table.count as usize {
            if bitmap_get(bitmap, index) {
                actual_present += 1;
            }

            index += 1;
        }

        if actual_present != table.present as usize {
            return Err(GeneratorError::Corrupt(
                "presence bitmap count does not match header",
            ));
        }

        // Unused high bits in the final byte must be zero.
        let remaining = table.count as usize & 7;

        if remaining != 0 && !bitmap.is_empty() {
            let valid_mask = ((1u16 << remaining) - 1) as u8;

            if bitmap[bitmap.len() - 1] & !valid_mask != 0 {
                return Err(GeneratorError::Corrupt(
                    "presence bitmap contains bits outside owner range",
                ));
            }
        }

        let mut last = None;
        let mut ordinal = 0;

        while ordinal <= table.present as usize {
            let offset = const_try!(self.owner_offset(table, ordinal));

            if offset > self.stream_data_len {
                return Err(GeneratorError::Corrupt(
                    "owner offset exceeds stream length",
                ));
            }

            if let Some(previous) = last
                && offset < previous
            {
                return Err(GeneratorError::Corrupt("non-monotonic owner offsets"));
            }

            last = Some(offset);
            ordinal += 1;
        }

        Ok(())
    }
}

#[derive(Clone, Copy)]
struct AtomView<'a> {
    class: Option<Class>,
    text: &'a str,
}

// ============================================================================
// Runtime decoder / renderer
// ============================================================================

struct GeneratorRenderer<'db, 'bytes, 'emit> {
    db: &'db GeneratorDb<'bytes>,
    emit: &'emit mut dyn FnMut(&mut String, Option<Class>, &str),
    bracket_stack: Vec<Class>,
}

impl GeneratorRenderer<'_, '_, '_> {
    fn render(
        &mut self,
        cursor: &mut GeneratorCursor<'_>,
        out: &mut String,
    ) -> Result<(), GeneratorError> {
        while !cursor.is_eof() {
            let opcode = cursor.u8()?;

            if opcode < OP_ATOM_U16 {
                if opcode >= self.db.direct_atoms {
                    return Err(GeneratorError::Corrupt("direct atom id out of range"));
                }

                self.atom(opcode as u16, out)?;
                continue;
            }

            match opcode {
                OP_ATOM_U16 => self.atom(cursor.u16()?, out)?,
                OP_RAW_U8 => {
                    let len = cursor.u8()? as usize;
                    self.literal(cursor, out, None, len)?;
                }
                OP_RAW_U16 => {
                    let len = cursor.u16()? as usize;
                    self.literal(cursor, out, None, len)?;
                }
                OP_SPAN_U8_BASE..=OP_SPAN_U8_LAST => {
                    let class = class_from_u8(opcode - OP_SPAN_U8_BASE)?;
                    let len = cursor.u8()? as usize;
                    self.literal(cursor, out, Some(class), len)?;
                }
                OP_SPAN_U16 => {
                    let class = class_from_u8(cursor.u8()?)?;
                    let len = cursor.u16()? as usize;
                    self.literal(cursor, out, Some(class), len)?;
                }
                OP_LPAREN => self.open_bracket(out, "("),
                OP_RPAREN => self.close_bracket(out, ")"),
                OP_LCURLY => self.open_bracket(out, "{"),
                OP_RCURLY => self.close_bracket(out, "}"),
                OP_LBRACKET => self.open_bracket(out, "["),
                OP_RBRACKET => self.close_bracket(out, "]"),
                _ => return Err(GeneratorError::Corrupt("unknown generator opcode")),
            }
        }

        Ok(())
    }

    fn atom(&mut self, id: u16, out: &mut String) -> Result<(), GeneratorError> {
        let atom = self.db.atom(id)?;
        (self.emit)(out, atom.class, atom.text);
        Ok(())
    }

    fn literal(
        &mut self,
        cursor: &mut GeneratorCursor<'_>,
        out: &mut String,
        class: Option<Class>,
        len: usize,
    ) -> Result<(), GeneratorError> {
        let text = str::from_utf8(cursor.bytes(len)?)?;
        (self.emit)(out, class, text);
        Ok(())
    }

    fn open_bracket(&mut self, out: &mut String, text: &str) {
        let class = Class::bracket(self.bracket_stack.len());
        self.bracket_stack.push(class);
        (self.emit)(out, Some(class), text);
    }

    fn close_bracket(&mut self, out: &mut String, text: &str) {
        // Display-only: unmatched closing brackets are legal input and receive
        // Bracket1, matching the permissive behavior of the old Builder.
        let class = self.bracket_stack.pop().unwrap_or(Class::Bracket1);
        (self.emit)(out, Some(class), text);
    }
}

struct GeneratorCursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> GeneratorCursor<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn is_eof(&self) -> bool {
        self.pos == self.bytes.len()
    }

    fn u8(&mut self) -> Result<u8, GeneratorError> {
        let value = *self.bytes.get(self.pos).ok_or(GeneratorError::Corrupt(
            "unexpected end of generator stream",
        ))?;

        self.pos += 1;
        Ok(value)
    }

    fn u16(&mut self) -> Result<u16, GeneratorError> {
        let bytes = self.bytes(2)?;
        Ok(u16::from_le_bytes(bytes.try_into().unwrap()))
    }

    fn bytes(&mut self, len: usize) -> Result<&'a [u8], GeneratorError> {
        let end = self
            .pos
            .checked_add(len)
            .ok_or(GeneratorError::Corrupt("generator cursor overflow"))?;

        let result = self
            .bytes
            .get(self.pos..end)
            .ok_or(GeneratorError::Corrupt(
                "unexpected end of generator stream",
            ))?;

        self.pos = end;
        Ok(result)
    }
}

// ============================================================================
// Binary helpers
// ============================================================================

const fn read_u16_at(bytes: &[u8], pos: usize) -> Result<u16, GeneratorError> {
    let end = match pos.checked_add(2) {
        Some(end) => end,
        None => return Err(GeneratorError::Corrupt("u16 offset overflow")),
    };

    if end > bytes.len() {
        return Err(GeneratorError::Corrupt("u16 out of bounds"));
    }

    Ok(u16::from_le_bytes([bytes[pos], bytes[pos + 1]]))
}

const fn read_u32_at(bytes: &[u8], pos: usize) -> Result<u32, GeneratorError> {
    let end = match pos.checked_add(4) {
        Some(end) => end,
        None => return Err(GeneratorError::Corrupt("u32 offset overflow")),
    };

    if end > bytes.len() {
        return Err(GeneratorError::Corrupt("u32 out of bounds"));
    }

    Ok(u32::from_le_bytes([
        bytes[pos],
        bytes[pos + 1],
        bytes[pos + 2],
        bytes[pos + 3],
    ]))
}

const fn checked_add(a: usize, b: usize) -> Result<usize, GeneratorError> {
    match a.checked_add(b) {
        Some(value) => Ok(value),
        None => Err(GeneratorError::Corrupt("section offset overflow")),
    }
}

const fn checked_mul(a: usize, b: usize) -> Result<usize, GeneratorError> {
    match a.checked_mul(b) {
        Some(value) => Ok(value),
        None => Err(GeneratorError::Corrupt("section size overflow")),
    }
}

fn class_from_u8(value: u8) -> Result<Class, GeneratorError> {
    if value > MAX_CLASS {
        return Err(GeneratorError::Corrupt("invalid class id"));
    }

    Ok(Class::from_repr(value).unwrap())
}
