use crate::common::{
    DamageSlot, EntityKind, Error, HEADER_LEN, MAGIC, OP_AGAINST, OP_AXIS, OP_BIN_BASE, OP_BIN_MAX,
    OP_CAPPED, OP_CTX, OP_EXPR_MATCH_BLOCK, OP_EXPR_MATCH_INLINE, OP_GROUP, OP_MAP_MATCH_BLOCK,
    OP_MAP_MATCH_INLINE, OP_MATCH_BLOCK, OP_MATCH_INLINE, OP_MAX, OP_MAX_ZERO, OP_NEG,
    OP_NUM_CONST, OP_NUM_F32, OP_NUM_I8, OP_NUM_U8, OP_NUMERIC_TABLE, OP_REF_LOCAL, VERSION,
};
use crate::common::{ParseError, const_try};
use crate::markup::{Html, Markup};
#[allow(unused_imports)]
use crate::prelude::*;
use core::fmt::{self, Display};
use heck::ToPascalCase;
use types::{TargetGroup, TargetKind};

#[repr(u8)]
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, strum::EnumString, strum::IntoStaticStr, strum::FromRepr,
)]
pub enum Class {
    Comment,
    String,
    Lifetime,
    Keyword,
    Control,
    Constant,
    Type,
    Primitive,
    Number,
    Boolean,
    Macro,
    Function,
    Variable,
    Bracket1,
    Bracket2,
    Bracket3,
}

/// The language a formula is rendered in
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Language {
    /// As the generated Rust functions read: `match level { ..8 => 35.0, … }`
    #[default]
    Rust,
    /// An expression that runs where `ctx` is in scope. A `match` becomes a
    /// `switch` in an arrow function called at once, as a `switch` is not an
    /// expression: `(() => { switch (true) { case ctx.level < 8: return 35; … } })()`
    JavaScript,
}

impl Class {
    pub const fn bracket(depth: usize) -> Self {
        match depth % 3 {
            0 => Self::Bracket1,
            1 => Self::Bracket2,
            2 => Self::Bracket3,
            _ => unreachable!(),
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct Layout {
    constant_pool: usize,
    match_offsets: usize,
    champion_bases: usize,
    item_entries: usize,
    rune_entries: usize,
    formula_offsets: usize,
    match_data: usize,
    formula_data: usize,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct FormulaDb<'a> {
    bytes: &'a [u8],
    constants: u16,
    matches: u16,
    champions: u16,
    items: u16,
    runes: u16,
    formulas: u16,
    match_data_len: u32,
    layout: Layout,
}

impl<'a> FormulaDb<'a> {
    pub const fn new(bytes: &'a [u8]) -> Result<Self, ParseError> {
        let mut this = Self {
            bytes,
            constants: 0,
            matches: 0,
            champions: 0,
            items: 0,
            runes: 0,
            formulas: 0,
            match_data_len: 0,
            layout: Layout {
                constant_pool: 0,
                match_offsets: 0,
                champion_bases: 0,
                item_entries: 0,
                rune_entries: 0,
                formula_offsets: 0,
                match_data: 0,
                formula_data: 0,
            },
        };

        const_try!(this.parse());
        Ok(this)
    }

    pub const fn u16_at(&self, offset: usize) -> Result<u16, ParseError> {
        let end = match offset.checked_add(2) {
            Some(end) => end,
            None => return Err(ParseError::Corrupt("offset overflow")),
        };
        if end > self.bytes.len() {
            return Err(ParseError::Corrupt("u16 out of bounds"));
        }
        Ok(u16::from_le_bytes([
            self.bytes[offset],
            self.bytes[offset + 1],
        ]))
    }

    pub const fn u32_at(&self, offset: usize) -> Result<u32, ParseError> {
        let end = match offset.checked_add(4) {
            Some(end) => end,
            None => return Err(ParseError::Corrupt("offset overflow")),
        };
        if end > self.bytes.len() {
            return Err(ParseError::Corrupt("u32 out of bounds"));
        }
        Ok(u32::from_le_bytes([
            self.bytes[offset],
            self.bytes[offset + 1],
            self.bytes[offset + 2],
            self.bytes[offset + 3],
        ]))
    }

    pub const fn parse(&mut self) -> Result<(), ParseError> {
        if self.bytes.len() < HEADER_LEN {
            return Err(ParseError::Corrupt("buffer is shorter than header"));
        }

        if self.bytes[0] != MAGIC[0]
            || self.bytes[1] != MAGIC[1]
            || self.bytes[2] != MAGIC[2]
            || self.bytes[3] != MAGIC[3]
        {
            return Err(ParseError::Corrupt("bad magic"));
        }

        if self.bytes[4] != VERSION {
            return Err(ParseError::Corrupt("unsupported version"));
        }

        if const_try!(self.u16_at(6)) as usize != HEADER_LEN {
            return Err(ParseError::Corrupt("unexpected header length"));
        }

        let constants = const_try!(self.u16_at(8));
        let matches = const_try!(self.u16_at(10));
        let champions = const_try!(self.u16_at(12));
        let items = const_try!(self.u16_at(14));
        let runes = const_try!(self.u16_at(16));
        let formulas = const_try!(self.u16_at(18));
        let match_data_len = const_try!(self.u32_at(20));

        if constants > 256 || matches > 256 {
            return Err(ParseError::Corrupt("u8-indexed pool exceeds 256 entries"));
        }

        let constant_pool = HEADER_LEN;
        let match_offsets = const_try!(Self::checked_add(constant_pool, constants as usize * 4));
        let champion_bases =
            const_try!(Self::checked_add(match_offsets, (matches as usize + 1) * 4));
        let item_entries = const_try!(Self::checked_add(champion_bases, champions as usize * 2));
        let rune_entries = const_try!(Self::checked_add(item_entries, items as usize * 3));
        let formula_offsets = const_try!(Self::checked_add(rune_entries, runes as usize * 3));
        let match_data = const_try!(Self::checked_add(
            formula_offsets,
            (formulas as usize + 1) * 4
        ));
        let formula_data = const_try!(Self::checked_add(match_data, match_data_len as usize));

        if formula_data > self.bytes.len() {
            return Err(ParseError::Corrupt("section layout exceeds buffer"));
        }

        *self = Self {
            bytes: self.bytes,
            constants,
            matches,
            champions,
            items,
            runes,
            formulas,
            match_data_len,
            layout: Layout {
                constant_pool,
                match_offsets,
                champion_bases,
                item_entries,
                rune_entries,
                formula_offsets,
                match_data,
                formula_data,
            },
        };

        self.validate_offsets()
    }

    pub const fn champion_formula_id(&self, id: u16, local: u8) -> Option<u16> {
        if id >= self.champions {
            return None;
        }

        let base = match self.u16_at(self.layout.champion_bases + id as usize * 2) {
            Ok(value) => value,
            Err(_) => return None,
        };
        match base.checked_add(local as u16) {
            Some(id) if id < self.formulas => Some(id),
            _ => None,
        }
    }

    pub const fn item_or_rune_formula_id(
        &self,
        kind: EntityKind,
        id: u16,
        slot: DamageSlot,
    ) -> Option<u16> {
        let (count, start) = match kind {
            EntityKind::Item => (self.items, self.layout.item_entries),
            EntityKind::Rune => (self.runes, self.layout.rune_entries),
            EntityKind::Champion => return None,
        };

        if id >= count {
            return None;
        }

        let pos = start + id as usize * 3;
        let first = match self.u16_at(pos) {
            Ok(value) => value,
            Err(_) => return None,
        };
        if pos + 2 >= self.bytes.len() {
            return None;
        }
        let mask = self.bytes[pos + 2];
        let bit = slot.bit();

        if mask & bit == 0 {
            return None;
        }

        let before_mask = if slot as u8 == 0 {
            0
        } else {
            mask & ((1u8 << slot as u8) - 1)
        };

        let rank = before_mask.count_ones() as u16;
        match first.checked_add(rank) {
            Some(id) if id < self.formulas => Some(id),
            _ => None,
        }
    }

    pub const fn formula_bytes(&self, formula_id: u16) -> Option<&'a [u8]> {
        if formula_id >= self.formulas {
            return None;
        }

        let start = match self.formula_offset(formula_id) {
            Ok(value) => value as usize,
            Err(_) => return None,
        };
        let end = match self.formula_offset(formula_id + 1) {
            Ok(value) => value as usize,
            Err(_) => return None,
        };

        if start > end || end > self.bytes.len() - self.layout.formula_data {
            return None;
        }
        Some(
            self.bytes
                .split_at(self.layout.formula_data + start)
                .1
                .split_at(end - start)
                .0,
        )
    }

    /// Renders a formula as text. `ctx_name` names the `ctx` variables, `map_name` the
    /// modes of map matches, and `local_ref_name` the formulas a formula refers to
    pub fn render_formula_plain<FC, FM, FR>(
        &self,
        formula_id: u16,
        mut ctx_name: FC,
        mut map_name: FM,
        mut local_ref_name: FR,
    ) -> Result<String, Error>
    where
        FC: FnMut(u8) -> String,
        FM: FnMut(u8) -> String,
        FR: FnMut(u8) -> FnBuilder,
    {
        let mut emit = |out: &mut String, _: Option<Class>, text: &str| out.push_str(text);

        self.render_formula(
            Language::Rust,
            formula_id,
            &mut ctx_name,
            &mut map_name,
            &mut local_ref_name,
            &mut emit,
        )
    }

    pub fn render_formula_html<FC, FM, FR>(
        &self,
        formula_id: u16,
        ctx_name: FC,
        map_name: FM,
        local_ref_name: FR,
    ) -> Result<String, Error>
    where
        FC: FnMut(u8) -> String,
        FM: FnMut(u8) -> String,
        FR: FnMut(u8) -> FnBuilder,
    {
        self.render_formula_markup::<Html, _, _, _>(formula_id, ctx_name, map_name, local_ref_name)
            .map(Html::into_string)
    }

    /// Renders a formula into any [`Markup`], such as [`Html`] or [`crate::Spans`].
    pub fn render_formula_markup<M, FC, FM, FR>(
        &self,
        formula_id: u16,
        ctx_name: FC,
        map_name: FM,
        local_ref_name: FR,
    ) -> Result<M, Error>
    where
        M: Markup,
        FC: FnMut(u8) -> String,
        FM: FnMut(u8) -> String,
        FR: FnMut(u8) -> FnBuilder,
    {
        self.render_formula_in(
            Language::Rust,
            formula_id,
            ctx_name,
            map_name,
            local_ref_name,
        )
    }

    /// Renders a formula in `language` into any [`Markup`]. In JavaScript, a
    /// formula another one refers to is written `fn_struct.fn_type(ctx)`, so
    /// `local_ref_name` gives the names of the functions there
    pub fn render_formula_in<M, FC, FM, FR>(
        &self,
        language: Language,
        formula_id: u16,
        mut ctx_name: FC,
        mut map_name: FM,
        mut local_ref_name: FR,
    ) -> Result<M, Error>
    where
        M: Markup,
        FC: FnMut(u8) -> String,
        FM: FnMut(u8) -> String,
        FR: FnMut(u8) -> FnBuilder,
    {
        let mut markup = M::default();
        // The renderer threads a `String` through; this sink ignores it and writes `markup`.
        let mut emit = |_: &mut String, class: Option<Class>, text: &str| markup.push(class, text);

        self.render_formula(
            language,
            formula_id,
            &mut ctx_name,
            &mut map_name,
            &mut local_ref_name,
            &mut emit,
        )?;

        Ok(markup)
    }

    fn render_formula(
        &self,
        language: Language,
        formula_id: u16,
        ctx_name: &mut dyn FnMut(u8) -> String,
        map_name: &mut dyn FnMut(u8) -> String,
        local_ref_name: &mut dyn FnMut(u8) -> FnBuilder,
        emit: &mut dyn FnMut(&mut String, Option<Class>, &str),
    ) -> Result<String, Error> {
        let bytes = self
            .formula_bytes(formula_id)
            .ok_or(Error::Corrupt("formula id out of range"))?;

        let mut cursor = Cursor::new(bytes);
        let mut out = String::new();

        let mut renderer = FormulaRenderer {
            db: self,
            ctx_name,
            map_name,
            local_ref_name,
            emit,
            bracket_stack: Vec::new(),
            axis_scope: false,
            language,
            silent: false,
            extra_indent: 0,
        };

        renderer.expr(&mut cursor, &mut out)?;

        if !cursor.is_eof() {
            return Err(Error::Corrupt("formula has trailing bytecode"));
        }

        Ok(out)
    }

    fn constant(&self, id: u8) -> Result<f32, Error> {
        if id as u16 >= self.constants {
            return Err(Error::Corrupt("constant id out of range"));
        }
        let pos = self.layout.constant_pool + id as usize * 4;
        Ok(f32::from_bits(self.u32_at(pos)?))
    }

    fn match_bytes(&self, id: u8) -> Result<&'a [u8], Error> {
        if id as u16 >= self.matches {
            return Err(Error::Corrupt("match id out of range"));
        }

        let start = self.match_offset(id as u16)? as usize;
        let end = self.match_offset(id as u16 + 1)? as usize;

        if end < start || end > self.match_data_len as usize {
            return Err(Error::Corrupt("bad match offset"));
        }

        self.bytes
            .get(self.layout.match_data + start..self.layout.match_data + end)
            .ok_or(Error::Corrupt("match slice out of bounds"))
    }

    const fn match_offset(&self, index: u16) -> Result<u32, ParseError> {
        self.u32_at(self.layout.match_offsets + index as usize * 4)
    }

    const fn formula_offset(&self, index: u16) -> Result<u32, ParseError> {
        self.u32_at(self.layout.formula_offsets + index as usize * 4)
    }

    const fn validate_offsets(&self) -> Result<(), ParseError> {
        let mut last = 0u32;

        let mut index = 0usize;
        while index <= self.matches as usize {
            let value = const_try!(self.match_offset(index as u16));

            if value < last || value > self.match_data_len {
                return Err(ParseError::Corrupt("non-monotonic match offsets"));
            }

            last = value;
            index += 1;
        }

        if last != self.match_data_len {
            return Err(ParseError::Corrupt(
                "match offsets do not end at match_data_len",
            ));
        }

        let formula_data_len = self.bytes.len() - self.layout.formula_data;
        let mut last = 0u32;

        let mut index = 0usize;
        while index <= self.formulas as usize {
            let value = const_try!(self.formula_offset(index as u16));

            if value < last || value as usize > formula_data_len {
                return Err(ParseError::Corrupt("non-monotonic formula offsets"));
            }

            last = value;
            index += 1;
        }

        if last as usize != formula_data_len {
            return Err(ParseError::Corrupt(
                "formula offsets do not end at formula data end",
            ));
        }

        Ok(())
    }

    const fn checked_add(a: usize, b: usize) -> Result<usize, ParseError> {
        match a.checked_add(b) {
            Some(value) => Ok(value),
            None => Err(ParseError::Corrupt("section offset overflow")),
        }
    }
}

pub struct FnBuilder {
    pub fn_struct: String,
    pub fn_type: String,
    pub fn_tag: String,
}

#[derive(Clone, Copy)]
enum MatchRenderLayout {
    Inline,
    Block {
        arm_indent_units: u8,
        close_indent_units: u8,
    },
}

struct FormulaRenderer<'db, 'bytes, 'cb> {
    db: &'db FormulaDb<'bytes>,
    ctx_name: &'cb mut dyn FnMut(u8) -> String,
    map_name: &'cb mut dyn FnMut(u8) -> String,
    local_ref_name: &'cb mut dyn FnMut(u8) -> FnBuilder,
    emit: &'cb mut dyn FnMut(&mut String, Option<Class>, &str),
    bracket_stack: Vec<Class>,
    axis_scope: bool,
    language: Language,
    /// Reads without writing, to look ahead at the patterns of a match
    silent: bool,
    /// Added to every indent, as a JavaScript `switch` nests deeper than a `match`
    extra_indent: u8,
}

impl FormulaRenderer<'_, '_, '_> {
    fn expr(&mut self, cursor: &mut Cursor<'_>, out: &mut String) -> Result<(), Error> {
        match self.language {
            Language::Rust => self.rust_expr(cursor, out),
            Language::JavaScript => self.js_expr(cursor, out),
        }
    }

    /// An expression as Rust writes it. The operands of numbers, groups,
    /// negations and binary operators go through [`Self::expr`], so JavaScript
    /// renders those through here too
    fn rust_expr(&mut self, cursor: &mut Cursor<'_>, out: &mut String) -> Result<(), Error> {
        let opcode = cursor.u8()?;
        match opcode {
            OP_NUM_U8 => {
                let value = cursor.u8()?;
                self.styled(out, Class::Number, &value.to_string());
            }
            OP_NUM_I8 => {
                let value = cursor.u8()? as i8;
                self.styled(out, Class::Number, &value.to_string());
            }
            OP_NUM_CONST => {
                let value = self.db.constant(cursor.u8()?)?;
                self.styled(out, Class::Number, &Self::format_f32(value));
            }
            OP_NUM_F32 => {
                let value = f32::from_bits(cursor.u32()?);
                self.styled(out, Class::Number, &Self::format_f32(value));
            }
            OP_AXIS => {
                if !self.axis_scope {
                    return Err(Error::Corrupt("axis outside numeric table"));
                }

                self.styled(out, Class::Variable, "axis");
            }
            OP_MAX => {
                self.expr(cursor, out)?;
                self.raw(out, ".");
                self.styled(out, Class::Function, "max");
                self.open_bracket(out, "(");
                self.expr(cursor, out)?;
                self.close_bracket(out, ")");
            }
            OP_CAPPED => {
                let targets = cursor.target_group()?;

                self.expr(cursor, out)?;
                self.raw(out, ".");
                self.styled(out, Class::Function, "min");
                self.open_bracket(out, "(");
                self.styled(out, Class::Function, targets.cap_method());
                self.open_bracket(out, "(");
                self.expr(cursor, out)?;
                self.close_bracket(out, ")");
                self.close_bracket(out, ")");
            }
            OP_AGAINST => {
                let targets = cursor.target_group()?;

                self.styled(out, Class::Function, targets.against_method());
                self.open_bracket(out, "(");
                self.expr(cursor, out)?;
                self.raw(out, ", ");
                self.expr(cursor, out)?;
                self.close_bracket(out, ")");
            }
            OP_MAX_ZERO => {
                self.expr(cursor, out)?;
                self.raw(out, ".");
                self.styled(out, Class::Function, "max");
                self.open_bracket(out, "(");
                self.styled(out, Class::Number, "0.0");
                self.close_bracket(out, ")");
            }
            OP_NUMERIC_TABLE => {
                if self.axis_scope {
                    return Err(Error::Corrupt("nested numeric table"));
                }

                let count = cursor.u8()?;

                self.open_bracket(out, "{");
                self.raw(out, " ");
                self.styled(out, Class::Keyword, "let");
                self.raw(out, " ");
                self.styled(out, Class::Variable, "axis");
                self.raw(out, ": ");
                self.styled(out, Class::Primitive, "f32");
                self.raw(out, " = ");
                self.expr(cursor, out)?;
                self.raw(out, "; ");
                self.axis_scope = true;

                for _ in 0..count {
                    self.styled(out, Class::Control, "if");
                    self.raw(out, " ");
                    self.styled(out, Class::Variable, "axis");
                    self.raw(out, " < ");
                    self.expr(cursor, out)?;
                    self.raw(out, " ");
                    self.open_bracket(out, "{");
                    self.raw(out, " ");
                    self.expr(cursor, out)?;
                    self.raw(out, " ");
                    self.close_bracket(out, "}");
                    self.raw(out, " ");
                    self.styled(out, Class::Control, "else");
                    self.raw(out, " ");
                }

                self.open_bracket(out, "{");
                self.raw(out, " ");
                self.expr(cursor, out)?;
                self.raw(out, " ");
                self.close_bracket(out, "}");
                self.raw(out, " ");
                self.close_bracket(out, "}");
                self.axis_scope = false;
            }
            OP_CTX => {
                let name = (self.ctx_name)(cursor.u8()?);
                self.styled(out, Class::Variable, &name);
            }
            OP_REF_LOCAL => {
                let fn_builder = (self.local_ref_name)(cursor.u8()?);
                self.styled(out, Class::Type, &fn_builder.fn_struct);
                self.raw(out, "::");
                self.styled(out, Class::Function, &fn_builder.fn_type);
                self.open_bracket(out, "(");
                self.styled(out, Class::Constant, &fn_builder.fn_tag.to_pascal_case());
                self.close_bracket(out, ")");
            }
            OP_MATCH_INLINE => {
                let id = cursor.u8()?;
                self.render_match(id, MatchRenderLayout::Inline, out)?;
            }
            OP_MATCH_BLOCK => {
                let id = cursor.u8()?;
                let arm_indent_units = cursor.u8()?;
                let close_indent_units = cursor.u8()?;
                self.render_match(
                    id,
                    MatchRenderLayout::Block {
                        arm_indent_units,
                        close_indent_units,
                    },
                    out,
                )?;
            }
            OP_EXPR_MATCH_INLINE => {
                self.render_expr_match(cursor, MatchRenderLayout::Inline, out)?
            }
            OP_EXPR_MATCH_BLOCK => {
                let arm_indent_units = cursor.u8()?;
                let close_indent_units = cursor.u8()?;

                self.render_expr_match(
                    cursor,
                    MatchRenderLayout::Block {
                        arm_indent_units,
                        close_indent_units,
                    },
                    out,
                )?;
            }
            OP_MAP_MATCH_INLINE => self.render_map_match(cursor, MatchRenderLayout::Inline, out)?,
            OP_MAP_MATCH_BLOCK => {
                let arm_indent_units = cursor.u8()?;
                let close_indent_units = cursor.u8()?;

                self.render_map_match(
                    cursor,
                    MatchRenderLayout::Block {
                        arm_indent_units,
                        close_indent_units,
                    },
                    out,
                )?;
            }
            OP_GROUP => {
                self.open_bracket(out, "(");
                self.expr(cursor, out)?;
                self.close_bracket(out, ")");
            }
            OP_NEG => {
                self.raw(out, "-");
                self.expr(cursor, out)?;
            }
            OP_BIN_BASE..=OP_BIN_MAX => {
                cursor.pos -= 1;
                self.binary(cursor, out)?;
            }
            _ => return Err(Error::Corrupt("unknown expression opcode")),
        }
        Ok(())
    }

    fn binary(&mut self, cursor: &mut Cursor<'_>, out: &mut String) -> Result<(), Error> {
        let opcode = cursor.u8()?;

        let operator = match opcode & 0x03 {
            0 => "+",
            1 => "-",
            2 => "*",
            3 => "/",
            _ => unreachable!(),
        };

        let break_kind = (opcode >> 2) & 0x03;
        let indent = if break_kind == 0 { 0 } else { cursor.u8()? };

        self.expr(cursor, out)?;

        match break_kind {
            0 => {
                self.raw(out, " ");
                self.raw(out, operator);
                self.raw(out, " ");
            }
            1 => {
                self.raw(out, "\n");
                self.indent(out, indent);
                self.raw(out, operator);
                self.raw(out, " ");
            }
            2 => {
                self.raw(out, " ");
                self.raw(out, operator);
                self.raw(out, "\n");
                self.indent(out, indent);
            }
            _ => return Err(Error::Corrupt("reserved binary break kind")),
        }

        self.expr(cursor, out)?;

        Ok(())
    }

    fn render_match(
        &mut self,
        id: u8,
        layout: MatchRenderLayout,
        out: &mut String,
    ) -> Result<(), Error> {
        let bytes = self.db.match_bytes(id)?;
        let mut cursor = Cursor::new(bytes);
        let ctx = cursor.u8()?;
        let flags = cursor.u8()?;
        let arm_count = cursor.u8()?;

        self.styled(out, Class::Control, "match");
        self.raw(out, " ");

        let name = (self.ctx_name)(ctx);
        self.styled(out, Class::Variable, &name);

        if flags & 1 != 0 {
            self.raw(out, " ");
            self.styled(out, Class::Keyword, "as");
            self.raw(out, " ");
            self.styled(out, Class::Primitive, "u8");
        }

        self.raw(out, " ");
        self.open_bracket(out, "{");

        match layout {
            MatchRenderLayout::Inline => {
                self.raw(out, " ");
                for index in 0..arm_count {
                    self.render_match_arm(&mut cursor, out)?;
                    if index + 1 != arm_count {
                        self.raw(out, ", ");
                    }
                }
                self.raw(out, " ");
            }
            MatchRenderLayout::Block {
                arm_indent_units,
                close_indent_units,
            } => {
                for _ in 0..arm_count {
                    self.raw(out, "\n");
                    self.indent(out, arm_indent_units);
                    self.render_match_arm(&mut cursor, out)?;
                    self.raw(out, ",");
                }

                self.raw(out, "\n");
                self.indent(out, close_indent_units);
            }
        }

        self.close_bracket(out, "}");

        if !cursor.is_eof() {
            return Err(Error::Corrupt("match has trailing bytes"));
        }

        Ok(())
    }

    /// `match map { #[cold] Aram => …, _ => … }`. Every arm but the default is cold, so
    /// each one is marked `#[cold]`
    fn render_map_match(
        &mut self,
        cursor: &mut Cursor<'_>,
        layout: MatchRenderLayout,
        out: &mut String,
    ) -> Result<(), Error> {
        let arm_count = cursor.u8()?;

        self.styled(out, Class::Control, "match");
        self.raw(out, " ");
        self.styled(out, Class::Variable, "map");
        self.raw(out, " ");
        self.open_bracket(out, "{");

        // Each arm, and the default after them
        for index in 0..=arm_count {
            match layout {
                MatchRenderLayout::Inline if index == 0 => self.raw(out, " "),
                MatchRenderLayout::Inline => self.raw(out, ", "),
                MatchRenderLayout::Block {
                    arm_indent_units, ..
                } => {
                    self.raw(out, "\n");
                    self.indent(out, arm_indent_units);
                }
            }

            if index < arm_count {
                let name = (self.map_name)(cursor.u8()?);

                self.raw(out, "#");
                self.open_bracket(out, "[");
                self.styled(out, Class::Function, "cold");
                self.close_bracket(out, "]");

                // As rustfmt writes it, on its own line in a block
                match layout {
                    MatchRenderLayout::Inline => self.raw(out, " "),
                    MatchRenderLayout::Block {
                        arm_indent_units, ..
                    } => {
                        self.raw(out, "\n");
                        self.indent(out, arm_indent_units);
                    }
                }

                self.styled(out, Class::Constant, &name);
            } else {
                self.raw(out, "_");
            }

            self.raw(out, " => ");
            self.render_expression_arm(cursor, layout, out)?;
        }

        match layout {
            MatchRenderLayout::Inline => self.raw(out, " "),
            MatchRenderLayout::Block {
                close_indent_units, ..
            } => {
                self.raw(out, "\n");
                self.indent(out, close_indent_units);
            }
        }

        self.close_bracket(out, "}");

        Ok(())
    }

    fn render_expression_arm(
        &mut self,
        cursor: &mut Cursor<'_>,
        layout: MatchRenderLayout,
        out: &mut String,
    ) -> Result<(), Error> {
        match cursor.u8()? {
            0 => {
                self.expr(cursor, out)?;

                if let MatchRenderLayout::Block { .. } = layout {
                    self.raw(out, ",");
                }
            }
            2 => self.expr(cursor, out)?,
            1 => {
                let body_indent_units = cursor.u8()?;
                let close_indent_units = cursor.u8()?;

                // A block has no comma after it
                self.open_bracket(out, "{");
                self.raw(out, "\n");
                self.indent(out, body_indent_units);
                self.expr(cursor, out)?;
                self.raw(out, "\n");
                self.indent(out, close_indent_units);
                self.close_bracket(out, "}");
            }
            _ => return Err(Error::Corrupt("unknown expression arm body")),
        }
        Ok(())
    }

    fn render_expr_match(
        &mut self,
        cursor: &mut Cursor<'_>,
        layout: MatchRenderLayout,
        out: &mut String,
    ) -> Result<(), Error> {
        let ctx = cursor.u8()?;
        let flags = cursor.u8()?;

        if flags > 1 {
            return Err(Error::Corrupt("unknown expression match flags"));
        }

        let count = cursor.u8()?;

        if count == 0 {
            return Err(Error::Corrupt("empty expression match"));
        }

        self.styled(out, Class::Control, "match");
        self.raw(out, " ");

        let name = (self.ctx_name)(ctx);

        self.styled(out, Class::Variable, &name);

        if flags == 1 {
            self.raw(out, " ");
            self.styled(out, Class::Keyword, "as");
            self.raw(out, " ");
            self.styled(out, Class::Primitive, "u8");
        }

        self.raw(out, " ");
        self.open_bracket(out, "{");

        for index in 0..count {
            match layout {
                MatchRenderLayout::Inline if index == 0 => self.raw(out, " "),
                MatchRenderLayout::Inline => self.raw(out, ", "),
                MatchRenderLayout::Block {
                    arm_indent_units, ..
                } => {
                    self.raw(out, "\n");
                    self.indent(out, arm_indent_units);
                }
            }

            let pattern = cursor.u8()?;

            self.render_pattern(cursor, out, pattern)?;
            self.raw(out, " => ");
            self.render_expression_arm(cursor, layout, out)?;
        }

        match layout {
            MatchRenderLayout::Inline => self.raw(out, " "),
            MatchRenderLayout::Block {
                close_indent_units, ..
            } => {
                self.raw(out, "\n");
                self.indent(out, close_indent_units);
            }
        }

        self.close_bracket(out, "}");

        Ok(())
    }

    fn render_match_arm(&mut self, cursor: &mut Cursor<'_>, out: &mut String) -> Result<(), Error> {
        let pattern = cursor.u8()?;

        self.render_pattern(cursor, out, pattern)?;
        self.raw(out, " => ");
        self.render_encoded_number(cursor, out)
    }

    fn render_pattern(
        &mut self,
        cursor: &mut Cursor<'_>,
        out: &mut String,
        pattern: u8,
    ) -> Result<(), Error> {
        match pattern {
            0 => {
                let value = cursor.u8()?;
                self.styled(out, Class::Number, &value.to_string());
            }
            1 => {
                self.raw(out, "..");
                let value = cursor.u8()?;
                self.styled(out, Class::Number, &value.to_string());
            }
            2 => {
                self.raw(out, "..=");
                let value = cursor.u8()?;
                self.styled(out, Class::Number, &value.to_string());
            }
            3 | 4 => {
                let start = cursor.u8()?;
                let end = cursor.u8()?;

                self.styled(out, Class::Number, &start.to_string());
                self.raw(out, if pattern == 3 { ".." } else { "..=" });
                self.styled(out, Class::Number, &end.to_string());
            }
            5 => {
                let value = cursor.u8()?;

                self.styled(out, Class::Number, &value.to_string());
                self.raw(out, "..");
            }
            _ => return Err(Error::Corrupt("unknown match pattern")),
        }
        Ok(())
    }

    fn render_encoded_number(
        &mut self,
        cursor: &mut Cursor<'_>,
        out: &mut String,
    ) -> Result<(), Error> {
        let text = match cursor.u8()? {
            OP_NUM_U8 => cursor.u8()?.to_string(),
            OP_NUM_I8 => (cursor.u8()? as i8).to_string(),
            OP_NUM_CONST => Self::format_f32(self.db.constant(cursor.u8()?)?),
            OP_NUM_F32 => Self::format_f32(f32::from_bits(cursor.u32()?)),
            _ => return Err(Error::Corrupt("match RHS is not a number opcode")),
        };

        self.styled(out, Class::Number, &text);

        Ok(())
    }

    fn styled(&mut self, out: &mut String, class: Class, text: &str) {
        if !self.silent {
            (self.emit)(out, Some(class), text);
        }
    }

    fn raw(&mut self, out: &mut String, text: &str) {
        if !self.silent {
            (self.emit)(out, None, text);
        }
    }

    fn open_bracket(&mut self, out: &mut String, text: &str) {
        let class = Class::bracket(self.bracket_stack.len());

        self.bracket_stack.push(class);
        self.styled(out, class, text);
    }

    fn close_bracket(&mut self, out: &mut String, text: &str) {
        let class = self.bracket_stack.pop().unwrap_or(Class::Bracket1);
        self.styled(out, class, text);
    }

    fn indent(&mut self, out: &mut String, units: u8) {
        for _ in 0..(units as usize + self.extra_indent as usize) * 2 {
            self.raw(out, " ");
        }
    }

    fn format_f32(value: f32) -> String {
        value.to_string()
    }
}

/// A match in JavaScript: its subject, and whether every pattern is one value,
/// so that `switch (subject)` can list them as they are
struct JsSubject {
    name: String,
    /// `as u8` in Rust
    cast: bool,
    exact: bool,
}

impl FormulaRenderer<'_, '_, '_> {
    fn js_expr(&mut self, cursor: &mut Cursor<'_>, out: &mut String) -> Result<(), Error> {
        let opcode = cursor.u8()?;

        match opcode {
            OP_AXIS => {
                if !self.axis_scope {
                    return Err(Error::Corrupt("axis outside numeric table"));
                }

                self.styled(out, Class::Variable, "axis");
            }
            OP_CAPPED => {
                let targets = cursor.target_group()?;

                self.js_math(cursor, out, "min")?;

                self.js_targets(out, targets);
                self.raw(out, " ? ");
                self.expr(cursor, out)?;
                self.raw(out, " : ");
                self.styled(out, Class::Constant, "Infinity");
                self.close_bracket(out, ")");
            }
            OP_AGAINST => {
                let targets = cursor.target_group()?;

                self.open_bracket(out, "(");
                self.js_targets(out, targets);
                self.raw(out, " ? ");
                self.expr(cursor, out)?;
                self.raw(out, " : ");
                self.expr(cursor, out)?;
                self.close_bracket(out, ")");
            }
            OP_MAX | OP_MAX_ZERO => {
                self.js_math(cursor, out, "max")?;

                match opcode {
                    OP_MAX => self.expr(cursor, out)?,
                    _ => self.styled(out, Class::Number, "0"),
                }

                self.close_bracket(out, ")");
            }
            OP_NUMERIC_TABLE => {
                if self.axis_scope {
                    return Err(Error::Corrupt("nested numeric table"));
                }

                let count = cursor.u8()?;

                self.js_open_closure(out);
                self.styled(out, Class::Keyword, "const");
                self.raw(out, " ");
                self.styled(out, Class::Variable, "axis");
                self.raw(out, " = ");
                self.expr(cursor, out)?;
                self.raw(out, "; ");
                self.axis_scope = true;

                for _ in 0..count {
                    self.styled(out, Class::Control, "if");
                    self.raw(out, " ");
                    self.open_bracket(out, "(");
                    self.styled(out, Class::Variable, "axis");
                    self.raw(out, " < ");
                    self.expr(cursor, out)?;
                    self.close_bracket(out, ")");
                    self.raw(out, " ");
                    self.js_return(cursor, out)?;
                    self.raw(out, " ");
                }

                self.js_return(cursor, out)?;
                self.axis_scope = false;
                self.js_close_closure(out);
            }
            OP_CTX => {
                let name = (self.ctx_name)(cursor.u8()?);
                self.js_ctx(out, &name);
            }
            OP_REF_LOCAL => {
                let fn_builder = (self.local_ref_name)(cursor.u8()?);
                self.styled(out, Class::Variable, &fn_builder.fn_struct);
                self.raw(out, ".");
                self.styled(out, Class::Function, &fn_builder.fn_type);
                self.open_bracket(out, "(");
                self.styled(out, Class::Variable, "ctx");
                self.close_bracket(out, ")");
            }
            OP_MATCH_INLINE | OP_MATCH_BLOCK => {
                let id = cursor.u8()?;
                let layout = self.layout(opcode == OP_MATCH_BLOCK, cursor)?;
                let bytes = self.db.match_bytes(id)?;
                let mut arms = Cursor::new(bytes);
                let ctx = arms.u8()?;
                let flags = arms.u8()?;
                let count = arms.u8()?;
                let subject = self.js_scan(ctx, flags & 1 != 0, count, arms, false)?;

                self.js_switch(&subject, count, layout, &mut arms, out, false)?;

                if !arms.is_eof() {
                    return Err(Error::Corrupt("match has trailing bytes"));
                }
            }
            OP_EXPR_MATCH_INLINE | OP_EXPR_MATCH_BLOCK => {
                let layout = self.layout(opcode == OP_EXPR_MATCH_BLOCK, cursor)?;
                let ctx = cursor.u8()?;
                let flags = cursor.u8()?;

                if flags > 1 {
                    return Err(Error::Corrupt("unknown expression match flags"));
                }

                let count = cursor.u8()?;

                if count == 0 {
                    return Err(Error::Corrupt("empty expression match"));
                }

                let subject = self.js_scan(ctx, flags == 1, count, *cursor, true)?;

                self.js_switch(&subject, count, layout, cursor, out, true)?;
            }
            OP_MAP_MATCH_INLINE | OP_MAP_MATCH_BLOCK => {
                let layout = self.layout(opcode == OP_MAP_MATCH_BLOCK, cursor)?;
                let count = cursor.u8()?;

                self.js_open_switch(out, layout, |this, out| this.js_ctx(out, "map"));

                for index in 0..=count {
                    self.js_case_start(out, layout);

                    if index < count {
                        let name = (self.map_name)(cursor.u8()?);

                        self.styled(out, Class::Control, "case");
                        self.raw(out, " ");
                        self.styled(out, Class::String, &format!("\"{name}\""));
                        self.raw(out, ": ");
                    } else {
                        self.styled(out, Class::Control, "default");
                        self.raw(out, ": ");
                    }

                    self.js_arm_body(cursor, out)?;
                }

                self.js_close_switch(out, layout);
            }
            // A match is a call here, which needs no parentheses
            OP_GROUP
                if matches!(
                    cursor.bytes.get(cursor.pos),
                    Some(
                        &(OP_MATCH_INLINE
                            | OP_MATCH_BLOCK
                            | OP_EXPR_MATCH_INLINE
                            | OP_EXPR_MATCH_BLOCK
                            | OP_MAP_MATCH_INLINE
                            | OP_MAP_MATCH_BLOCK)
                    )
                ) =>
            {
                self.expr(cursor, out)?;
            }
            // The rest reads the same in both languages
            _ => {
                cursor.pos -= 1;
                self.rust_expr(cursor, out)?;
            }
        }

        Ok(())
    }

    /// `Math.max(value, `, for the Rust method of the same name, whose receiver
    /// is an argument here and needs no group
    fn js_math(
        &mut self,
        cursor: &mut Cursor<'_>,
        out: &mut String,
        function: &str,
    ) -> Result<(), Error> {
        self.styled(out, Class::Type, "Math");
        self.raw(out, ".");
        self.styled(out, Class::Function, function);
        self.open_bracket(out, "(");

        if cursor.bytes.get(cursor.pos) == Some(&OP_GROUP) {
            cursor.pos += 1;
        }

        self.expr(cursor, out)?;
        self.raw(out, ", ");

        Ok(())
    }

    fn layout(&mut self, block: bool, cursor: &mut Cursor<'_>) -> Result<MatchRenderLayout, Error> {
        Ok(match block {
            true => MatchRenderLayout::Block {
                arm_indent_units: cursor.u8()?,
                close_indent_units: cursor.u8()?,
            },
            false => MatchRenderLayout::Inline,
        })
    }

    /// `ctx.name`, as every variable is a field of the context in JavaScript
    fn js_ctx(&mut self, out: &mut String, name: &str) {
        self.styled(out, Class::Variable, "ctx");
        self.raw(out, ".");
        self.styled(out, Class::Variable, name);
    }

    /// Whether the target is one of `targets`, in the shortest way
    fn js_targets(&mut self, out: &mut String, targets: TargetGroup) {
        let (operator, kinds) = match targets {
            TargetGroup::NonChampions => (" !== ", &[TargetKind::Champion][..]),
            _ => (" === ", targets.kinds()),
        };

        for (i, kind) in kinds.iter().enumerate() {
            if i != 0 {
                self.raw(out, " || ");
            }

            self.js_ctx(out, "target_kind");
            self.raw(out, operator);
            self.styled(out, Class::String, &format!("\"{}\"", <&str>::from(*kind)));
        }
    }

    /// Reads the patterns ahead, without writing them
    fn js_scan(
        &mut self,
        ctx: u8,
        cast: bool,
        count: u8,
        mut cursor: Cursor<'_>,
        expression_arms: bool,
    ) -> Result<JsSubject, Error> {
        let name = (self.ctx_name)(ctx);
        let silent = core::mem::replace(&mut self.silent, true);
        let mut exact = true;
        let mut scratch = String::new();
        let mut result = Ok(());

        for _ in 0..count {
            let pattern = match cursor.u8() {
                Ok(pattern) => pattern,
                Err(error) => {
                    result = Err(error);
                    break;
                }
            };

            exact &= pattern == 0;
            result = self
                .render_pattern(&mut cursor, &mut scratch, pattern)
                .and_then(|_| match expression_arms {
                    true => self.js_skip_arm(&mut cursor, &mut scratch),
                    false => self.render_encoded_number(&mut cursor, &mut scratch),
                });

            if result.is_err() {
                break;
            }
        }

        self.silent = silent;
        result?;

        Ok(JsSubject { name, cast, exact })
    }

    fn js_skip_arm(&mut self, cursor: &mut Cursor<'_>, out: &mut String) -> Result<(), Error> {
        match cursor.u8()? {
            0 | 2 => self.expr(cursor, out),
            1 => {
                cursor.u8()?;
                cursor.u8()?;
                self.expr(cursor, out)
            }
            _ => Err(Error::Corrupt("unknown expression arm body")),
        }
    }

    fn js_switch(
        &mut self,
        subject: &JsSubject,
        count: u8,
        layout: MatchRenderLayout,
        cursor: &mut Cursor<'_>,
        out: &mut String,
        expression_arms: bool,
    ) -> Result<(), Error> {
        self.js_open_switch(out, layout, |this, out| match subject.exact {
            true => this.js_subject(out, subject),
            false => this.styled(out, Class::Boolean, "true"),
        });

        for index in 0..count {
            let pattern = cursor.u8()?;

            self.js_case_start(out, layout);
            self.styled(out, Class::Control, "case");
            self.raw(out, " ");
            self.js_pattern(cursor, out, pattern, subject)?;
            self.raw(out, ": ");

            // The patterns cover every value only in Rust, where the subject
            // is an integer: the last arm takes the rest
            if index + 1 == count {
                self.styled(out, Class::Control, "default");
                self.raw(out, ": ");
            }

            match expression_arms {
                true => self.js_arm_body(cursor, out)?,
                false => {
                    self.styled(out, Class::Control, "return");
                    self.raw(out, " ");
                    self.render_encoded_number(cursor, out)?;
                    self.raw(out, ";");
                }
            }
        }

        self.js_close_switch(out, layout);

        Ok(())
    }

    /// `ctx.name`, or `Math.trunc(ctx.name)` for `name as u8`
    fn js_subject(&mut self, out: &mut String, subject: &JsSubject) {
        if !subject.cast {
            return self.js_ctx(out, &subject.name);
        }

        self.styled(out, Class::Type, "Math");
        self.raw(out, ".");
        self.styled(out, Class::Function, "trunc");
        self.open_bracket(out, "(");
        self.js_ctx(out, &subject.name);
        self.close_bracket(out, ")");
    }

    fn js_pattern(
        &mut self,
        cursor: &mut Cursor<'_>,
        out: &mut String,
        pattern: u8,
        subject: &JsSubject,
    ) -> Result<(), Error> {
        if subject.exact {
            return self.render_pattern(cursor, out, pattern);
        }

        let bound = |this: &mut Self, out: &mut String, operator: &str, value: u8| {
            this.js_subject(out, subject);
            this.raw(out, operator);
            this.styled(out, Class::Number, &value.to_string());
        };

        match pattern {
            0 => bound(self, out, " === ", cursor.u8()?),
            1 => bound(self, out, " < ", cursor.u8()?),
            2 => bound(self, out, " <= ", cursor.u8()?),
            3 | 4 => {
                let start = cursor.u8()?;
                let end = cursor.u8()?;

                bound(self, out, " >= ", start);
                self.raw(out, " && ");
                bound(self, out, if pattern == 3 { " < " } else { " <= " }, end);
            }
            5 => bound(self, out, " >= ", cursor.u8()?),
            _ => return Err(Error::Corrupt("unknown match pattern")),
        }

        Ok(())
    }

    /// `return body;`, whatever the layout of the arm in Rust
    fn js_arm_body(&mut self, cursor: &mut Cursor<'_>, out: &mut String) -> Result<(), Error> {
        match cursor.u8()? {
            0 | 2 => {}
            1 => {
                cursor.u8()?;
                cursor.u8()?;
            }
            _ => return Err(Error::Corrupt("unknown expression arm body")),
        }

        self.styled(out, Class::Control, "return");
        self.raw(out, " ");
        self.expr(cursor, out)?;
        self.raw(out, ";");

        Ok(())
    }

    fn js_return(&mut self, cursor: &mut Cursor<'_>, out: &mut String) -> Result<(), Error> {
        self.styled(out, Class::Control, "return");
        self.raw(out, " ");
        self.expr(cursor, out)?;
        self.raw(out, ";");

        Ok(())
    }

    fn js_open_closure(&mut self, out: &mut String) {
        self.open_bracket(out, "(");
        self.open_bracket(out, "(");
        self.close_bracket(out, ")");
        self.raw(out, " => ");
        self.open_bracket(out, "{");
        self.raw(out, " ");
    }

    fn js_close_closure(&mut self, out: &mut String) {
        self.raw(out, " ");
        self.close_bracket(out, "}");
        self.close_bracket(out, ")");
        self.open_bracket(out, "(");
        self.close_bracket(out, ")");
    }

    /// `(() => { switch (subject) {`, with the cases one per line in a block
    fn js_open_switch(
        &mut self,
        out: &mut String,
        layout: MatchRenderLayout,
        subject: impl FnOnce(&mut Self, &mut String),
    ) {
        self.open_bracket(out, "(");
        self.open_bracket(out, "(");
        self.close_bracket(out, ")");
        self.raw(out, " => ");
        self.open_bracket(out, "{");

        match layout {
            MatchRenderLayout::Inline => self.raw(out, " "),
            MatchRenderLayout::Block {
                close_indent_units, ..
            } => {
                self.raw(out, "\n");
                self.indent(out, close_indent_units + 1);
            }
        }

        self.styled(out, Class::Control, "switch");
        self.raw(out, " ");
        self.open_bracket(out, "(");
        subject(self, out);
        self.close_bracket(out, ")");
        self.raw(out, " ");
        self.open_bracket(out, "{");

        // The cases sit a level deeper than the arms of the match
        if let MatchRenderLayout::Block {
            arm_indent_units,
            close_indent_units,
        } = layout
        {
            let case = close_indent_units + 2;
            self.extra_indent += case.saturating_sub(arm_indent_units);
        }
    }

    fn js_case_start(&mut self, out: &mut String, layout: MatchRenderLayout) {
        match layout {
            MatchRenderLayout::Inline => self.raw(out, " "),
            MatchRenderLayout::Block {
                arm_indent_units, ..
            } => {
                self.raw(out, "\n");
                self.indent(out, arm_indent_units);
            }
        }
    }

    fn js_close_switch(&mut self, out: &mut String, layout: MatchRenderLayout) {
        match layout {
            MatchRenderLayout::Inline => {
                self.raw(out, " ");
                self.close_bracket(out, "}");
                self.raw(out, " ");
            }
            MatchRenderLayout::Block {
                arm_indent_units,
                close_indent_units,
            } => {
                let case = close_indent_units + 2;
                self.extra_indent -= case.saturating_sub(arm_indent_units);

                self.raw(out, "\n");
                self.indent(out, close_indent_units + 1);
                self.close_bracket(out, "}");
                self.raw(out, "\n");
                self.indent(out, close_indent_units);
            }
        }

        self.close_bracket(out, "}");
        self.close_bracket(out, ")");
        self.open_bracket(out, "(");
        self.close_bracket(out, ")");
    }
}

#[derive(Clone, Copy)]
struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    const fn new(bytes: &'a [u8]) -> Self {
        Self { bytes, pos: 0 }
    }

    fn is_eof(&self) -> bool {
        self.pos == self.bytes.len()
    }

    fn u8(&mut self) -> Result<u8, Error> {
        let value = *self
            .bytes
            .get(self.pos)
            .ok_or(Error::Corrupt("unexpected end of bytecode"))?;

        self.pos += 1;

        Ok(value)
    }

    /// Targets of a cap or a bonus, see [`OP_CAPPED`] and [`OP_AGAINST`]
    fn target_group(&mut self) -> Result<TargetGroup, Error> {
        TargetGroup::from_repr(self.u8()?).ok_or(Error::Corrupt("unknown group of targets"))
    }

    fn u32(&mut self) -> Result<u32, Error> {
        let end = self
            .pos
            .checked_add(4)
            .ok_or(Error::Corrupt("offset overflow"))?;

        let slice = self
            .bytes
            .get(self.pos..end)
            .ok_or(Error::Corrupt("unexpected end of bytecode"))?;

        self.pos = end;

        Ok(u32::from_le_bytes(slice.try_into().unwrap()))
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Bracket {
    LParen,
    RParen,
    LCurly,
    RCurly,
    LBracket,
    RBracket,
}

impl Bracket {
    const fn is_open(self) -> bool {
        matches!(self, Self::LParen | Self::LCurly | Self::LBracket)
    }
}

impl Display for Bracket {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::LParen => "(",
            Self::RParen => ")",
            Self::LCurly => "{",
            Self::RCurly => "}",
            Self::LBracket => "[",
            Self::RBracket => "]",
        })
    }
}

/// Builds highlighted Rust-like source into any [`Markup`].
pub struct GenericHighlighter<M: Markup> {
    inner: M,
    bracket_stack: Vec<Class>,
}

/// The HTML highlighter used by the web frontend.
pub type Highlighter = GenericHighlighter<Html>;

impl<M: Markup> Default for GenericHighlighter<M> {
    fn default() -> Self {
        Self {
            inner: M::default(),
            bracket_stack: Vec::new(),
        }
    }
}

impl<M: Markup> GenericHighlighter<M> {
    const MAX_LINE_WIDTH: usize = 48;
    /// Display width of the tab that indents each struct field.
    const INDENT_WIDTH: usize = 4;

    pub fn new() -> Self {
        Self::default()
    }

    pub fn into_markup(self) -> M {
        self.inner
    }

    pub fn push(&mut self, class: Class, value: impl Display) -> &mut Self {
        self.inner.push(Some(class), &value.to_string());
        self
    }

    /// Builds one standalone highlighted fragment, such as a comment body.
    pub fn span_markup(class: Class, value: impl Display) -> M {
        let mut out = M::default();

        out.push(Some(class), &value.to_string());
        out
    }

    /// Appends literal source text such as `" => "`.
    pub fn raw(&mut self, value: &str) -> &mut Self {
        self.inner.push_raw(value);
        self
    }

    pub fn text(&mut self, value: &str) -> &mut Self {
        self.inner.push(None, value);
        self
    }

    /// Appends a fragment that was already highlighted.
    pub fn fragment(&mut self, value: &M) -> &mut Self {
        self.inner.append(value);
        self
    }

    pub fn string(&mut self, value: impl Display) -> &mut Self {
        let value = format!("\"{value}\"");
        self.push(Class::String, value)
    }

    pub fn bracket(&mut self, bracket: Bracket) -> &mut Self {
        let class = if bracket.is_open() {
            let class = Class::bracket(self.bracket_stack.len());
            self.bracket_stack.push(class);
            class
        } else {
            self.bracket_stack.pop().unwrap_or(Class::Bracket1)
        };

        self.push(class, bracket)
    }

    pub fn field(&mut self, name: &str, class: Class, value: impl Display) -> &mut Self {
        self.push(Class::Variable, name).raw(": ");

        if class == Class::String {
            self.string(value);
        } else {
            self.push(class, value);
        }

        self.field_end()
    }

    /// Adds a field whose value is an already highlighted fragment.
    pub fn fragment_field(&mut self, name: &str, value: &M) -> &mut Self {
        self.push(Class::Variable, name)
            .raw(": ")
            .fragment(value)
            .field_end()
    }

    pub fn array_field<T: Display>(
        &mut self,
        name: &str,
        class: Class,
        values: impl IntoIterator<Item = T>,
    ) -> &mut Self {
        let values = values
            .into_iter()
            .map(|v| v.to_string())
            .collect::<Vec<_>>();

        let width = values.iter().map(|v| v.chars().count()).sum();

        self.list_field(name, &values, width, |h, value, _| {
            h.inner.push_value(class, value);
        })
    }

    /// Like [`Self::array_field`], for values that are already highlighted fragments.
    pub fn fragment_array_field(
        &mut self,
        name: &str,
        values: impl IntoIterator<Item = M>,
    ) -> &mut Self {
        let values = values.into_iter().collect::<Vec<_>>();
        let width = values.iter().map(M::width).sum();

        self.list_field(name, &values, width, |h, value, _| {
            h.fragment(value);
        })
    }

    pub fn tuple_field<T: Display, U: Display>(
        &mut self,
        name: &str,
        class: Class,
        values: &[(T, U)],
    ) -> &mut Self {
        if values.is_empty() {
            return self;
        }

        let values = values
            .iter()
            .map(|(field, value)| (field.to_string().to_pascal_case(), value.to_string()))
            .collect::<Vec<_>>();

        let width = values
            .iter()
            .map(|(field, value)| field.chars().count() + value.chars().count() + 2)
            .sum();

        self.list_field(name, &values, width, |h, (field, value), wrapped| {
            h.push(class, value)
                .raw(if wrapped { "\t" } else { " " })
                .push(Class::Type, field);
        })
    }

    /// Renders `name: [a, b],` on a single line when the whole line, indentation and
    /// trailing comma included, fits in [`Self::MAX_LINE_WIDTH`]. Otherwise each item
    /// goes on its own line. `width` is the sum of the plain-text width of every item.
    fn list_field<T>(
        &mut self,
        name: &str,
        values: &[T],
        width: usize,
        mut item: impl FnMut(&mut Self, &T, bool),
    ) -> &mut Self {
        let line_width = Self::INDENT_WIDTH
            + name.len()
            + 2
            + 1
            + width
            + values.len().saturating_sub(1) * 2
            + 1
            + 1;

        self.push(Class::Variable, name)
            .raw(": ")
            .bracket(Bracket::LBracket);

        if line_width <= Self::MAX_LINE_WIDTH {
            for (index, value) in values.iter().enumerate() {
                if index != 0 {
                    self.raw(", ");
                }

                item(self, value, false);
            }
        } else {
            for value in values {
                self.raw("\n\t\t");
                item(self, value, true);
                self.raw(",");
            }

            self.raw("\n\t");
        }

        self.bracket(Bracket::RBracket).field_end()
    }

    pub fn field_end(&mut self) -> &mut Self {
        self.raw(",\n\t")
    }

    pub fn global_struct(&mut self, name: &str) -> &mut Self {
        self.push(Class::Type, name)
            .raw(" ")
            .bracket(Bracket::LCurly)
            .raw("\n\t")
    }

    pub fn finish_struct(&mut self) -> &mut Self {
        if self.inner.strip_suffix(",\n\t") {
            self.inner.push_raw("\n");
        }

        self.bracket(Bracket::RCurly)
    }

    pub fn function_fragment(
        &mut self,
        owner: impl Display,
        function: impl Display,
        tag: impl Display,
        body: &M,
    ) -> &mut Self {
        self.function_head(owner, function, tag)
            .fragment(body)
            .raw("\n")
            .bracket(Bracket::RCurly)
    }

    fn function_head(
        &mut self,
        owner: impl Display,
        function: impl Display,
        tag: impl Display,
    ) -> &mut Self {
        self.push(Class::Keyword, "fn")
            .raw(" ")
            .push(Class::Type, owner)
            .raw("::")
            .push(Class::Function, function)
            .bracket(Bracket::LParen)
            .push(Class::Constant, tag.to_string().to_pascal_case())
            .bracket(Bracket::RParen)
            .raw(" ")
            .bracket(Bracket::LCurly)
            .raw("\n\t")
    }
}

/// HTML-only conveniences that take and return HTML strings.
impl GenericHighlighter<Html> {
    pub fn into_fragment(self) -> String {
        self.inner.into_string()
    }

    pub fn into_document(self, title: &str, css: &str) -> String {
        let inner = self.inner.into_string();
        let mut out = String::with_capacity(inner.len() + css.len() + 128);

        out.push_str("<html><head><title>");
        Html::push_escaped(&mut out, title);
        out.push_str("</title><style>");
        out.push_str(css);
        out.push_str("</style></head><body><pre>");
        out.push_str(&inner);
        out.push_str("</pre></body></html>");
        out
    }

    /// Builds one standalone highlighted span. Useful when an API adapter needs a small
    /// pre-highlighted fragment such as a comment body.
    pub fn span(class: Class, value: impl Display) -> String {
        Self::span_markup(class, value).into_string()
    }

    /// Adds a field whose value is already highlighted HTML generated by this crate.
    pub fn html_field(&mut self, name: &str, value_html: &str) -> &mut Self {
        self.push(Class::Variable, name)
            .raw(": ")
            .raw(value_html)
            .field_end()
    }

    pub fn pop(&mut self) -> &mut Self {
        self.inner.0.pop();
        self
    }

    pub fn function(
        &mut self,
        owner: impl Display,
        function: impl Display,
        tag: impl Display,
        body_html: &str,
    ) -> &mut Self {
        self.function_head(owner, function, tag)
            .raw(body_html)
            .raw("\n")
            .bracket(Bracket::RCurly)
    }
}
