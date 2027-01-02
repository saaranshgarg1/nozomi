//! `struct`, `enum`, `trait`, `impl`, `const`, `val` and `let`.

use super::patterns::{can_fail, MUT_TWICE};
use super::statements::keep_next;
use super::tokens::K;
use super::{is_upper, PResult, Parser};
use crate::ast::*;
use crate::lexer::{Keyword, Punct};
use crate::tree::NodeKind;

const ARROW: &str = "the type of what a function returns stands behind a `:`";

impl Parser<'_> {
    pub(super) fn deriving(&mut self) -> PResult<Vec<String>> {
        let mut out = Vec::new();

        if self.at_ident_text("deriving") {
            self.bump();

            loop {
                let mut name = self.ident()?;

                while self.at_p(Punct::Dot) && self.peek().touches {
                    self.bump();
                    name.push('.');
                    name.push_str(&self.ident()?);
                }

                out.push(name);

                if !self.eat_p(Punct::Comma) {
                    break;
                }
            }
        }

        Ok(out)
    }

    pub(super) fn generic_names(&mut self) -> PResult<Vec<String>> {
        let start = self.peek().span.start;
        let params = self.generic_params()?;

        if let Some(b) = params.iter().find(|b| !b.traits.is_empty()) {
            let span = start..self.peek().span.start;
            self.error(span, format!("a type has no bounds: write `{}: {}` on its `impl`", b.param, b.traits[0]));
        }

        Ok(params.into_iter().map(|b| b.param).collect())
    }

    /// `<T: Shape + Eq, U, const N: usize>`: names and bounds.
    pub(super) fn generic_params(&mut self) -> PResult<Vec<Bound>> {
        let mut out = Vec::new();

        if !self.at_p(Punct::Lt) {
            return Ok(out);
        }

        self.flat_node(NodeKind::Generics, |p| p.generic_params_inner(&mut out))?;
        Ok(out)
    }

    pub(super) fn generic_params_inner(&mut self, out: &mut Vec<Bound>) -> PResult<()> {
        self.bump(); // <
        self.not_empty();

        while !self.at_p(Punct::Gt) {
            if self.generic_param(out).is_err() || !self.at_p(Punct::Gt) && !self.eat_p(Punct::Comma) {
                let _ = self.error_here("expected `>`");
                self.skip_generics();
                return Ok(());
            }
        }

        self.bump(); // >
        Ok(())
    }

    fn generic_param(&mut self, out: &mut Vec<Bound>) -> PResult<()> {
        if self.eat_lifetime() {
            return Ok(());
        }

        if self.eat_kw(Keyword::Const) {
            let param = self.ident()?;
            self.expect_p(Punct::Colon)?;
            self.ty_atom()?;
            out.push(Bound { param, traits: Vec::new(), places: Vec::new(), items: Vec::new() });
        } else {
            let param = self.ident()?;
            let bound = self.trait_list()?;
            out.push(Bound { param, ..bound });
        }

        Ok(())
    }

    /// Goes behind the `>` of type parameters with a mistake, or to the end of the line.
    fn skip_generics(&mut self) {
        let mut depth = 1;

        while depth > 0 && !matches!(self.kind(), K::Newline | K::Indent | K::Dedent | K::Eof) {
            match self.bump().kind {
                K::P(Punct::Lt) => depth += 1,
                K::P(Punct::Gt) => depth -= 1,
                _ => {}
            }
        }
    }

    /// `: Shape + Iterator<Item = u32>`: the traits, and the types they are given.
    pub(super) fn trait_list(&mut self) -> PResult<Bound> {
        let mut bound = Bound { param: String::new(), traits: Vec::new(), places: Vec::new(), items: Vec::new() };

        if !self.eat_p(Punct::Colon) {
            return Ok(bound);
        }

        loop {
            let start = self.peek().span.start;

            if !self.eat_lifetime() {
                let mut name = self.ident()?;

                while self.at_p(Punct::Dot) && self.peek().touches {
                    self.bump();
                    name = format!("{name}.{}", self.ident()?);
                }

                bound.traits.push(name);
                bound.places.push(self.span_from(start));

                if self.at_p(Punct::Lt) {
                    self.bound_items(&mut bound.items)?;
                }
            }

            if !self.eat_p(Punct::Plus) {
                return Ok(bound);
            }
        }
    }

    /// The `<Item = u32>` of a bound.
    fn bound_items(&mut self, items: &mut Vec<(String, Type)>) -> PResult<()> {
        self.bump(); // <
        self.not_empty();

        while !self.at_p(Punct::Gt) {
            if self.kind() == K::Ident && self.peek_at(1).kind == K::P(Punct::Assign) {
                let name = self.bump_text();
                self.bump(); // =
                items.push((name, self.ty()?));
            } else if !self.eat_lifetime() {
                let start = self.peek().span.start;
                self.ty()?;
                let range = self.span_from(start);
                self.mistake(range, "a type in a bound has a name", "as in `Iterator<Item = u32>`", Vec::new());
            }

            if !self.eat_p(Punct::Comma) {
                break;
            }
        }

        self.expect_p(Punct::Gt)?;
        Ok(())
    }

    /// `type Item: Eq` in a trait, `type Item = u32` elsewhere.
    pub(super) fn type_item(&mut self, start: usize) -> PResult<Stmt> {
        self.bump(); // type
        let name = self.ident()?;
        let generics = self.generic_names()?;
        let bounds = self.trait_list()?.traits;
        let is_of_go = self.kind() == K::Ident && !self.at_line_end() && !self.keeps_tokens;

        // `type Celsius float64`
        if is_of_go {
            let (from, at) = (self.toks[self.pos - 1].span.end, self.peek().span.clone());
            let help = format!("write `type {name} = {}`", self.text());
            self.mistake(at.clone(), "a type stands behind a `=`", &help, vec![(from..at.start, " = ".into())]);
        }

        let has_type = is_of_go || self.eat_p(Punct::Assign);
        // `distinct` is a word only here.
        let is_distinct = has_type && self.at_ident_text("distinct");

        if is_distinct {
            self.bump();
        }

        let ty = if has_type { Some(self.node(NodeKind::Type, |p| p.ty())?) } else { None };

        // `type Id = string | number`
        if ty.is_some() && self.at_p(Punct::Pipe) {
            let help = format!("write `enum {name}`, and below it a line for each, such as `| Text String`");
            self.mistake(self.peek().span.clone(), "one of several types is an `enum`", &help, Vec::new());
            self.rest_of_line();
        }

        Ok(Stmt::Type(TypeItem { name, generics, bounds, is_distinct, ty, span: self.span_from(start) }))
    }

    /// A `val` line, or, in a form not parsed yet, a skipped declaration.
    pub(super) fn val_or_skip(&mut self, start: usize, default: bool) -> Stmt {
        let (pos, errors, steps) = (self.pos, self.errors.len(), self.steps.len());
        let line = self.val_line(start, default);

        while self.type_lines > 0 && line.is_ok() {
            self.type_lines -= 1;
            self.skip_newlines();

            if self.kind() == K::Dedent {
                self.bump();
            }
        }

        self.type_lines = 0;

        match line {
            Ok(v) if self.at_line_end() => Stmt::Val(v),
            _ => {
                self.pos = pos;
                self.errors.truncate(errors);
                self.steps.truncate(steps);
                self.skip_line();
                Stmt::Decl { kind: "val", span: self.span_from(start) }
            }
        }
    }

    pub(super) fn val_line(&mut self, start: usize, default: bool) -> PResult<ValDef> {
        self.bump(); // val
        let name = self.member_name()?;
        let bounds = self.generic_params()?;
        self.expect_p(Punct::Colon)?;
        let mut receiver = None;
        let first = self.peek_at(0).span.start;

        if self.at_p(Punct::Amp) && self.peek_at(1).kind == K::Ident && self.text_of(self.peek_at(1)) == "self" {
            self.node(NodeKind::TypeRef, |p| (p.bump(), p.bump()));
            receiver = Some(Receiver::Ref);
        } else if self.at_p(Punct::Amp)
            && self.peek_at(1).kind == K::Kw(Keyword::Mut)
            && self.peek_at(2).kind == K::Ident
            && self.text_of(self.peek_at(2)) == "self"
        {
            self.node(NodeKind::TypeRef, |p| (p.bump(), p.bump(), p.bump()));
            receiver = Some(Receiver::RefMut);
        } else if self.kind() == K::Ident && self.text() == "self" {
            self.bump();
            receiver = Some(Receiver::Value);
        }

        let mut listed_self = None;

        if receiver.is_some() {
            let fields = if self.at_p(Punct::LBrace) { Some(self.fields_of_self()?) } else { None };
            listed_self = Some(ListedSelf { fields, span: self.span_from(first) });
            self.arrow()?;
        }

        let mut params = Vec::new();

        loop {
            let (label, ty, default_value) = if self.at_p(Punct::Tilde) {
                self.node(NodeKind::LabeledParam, |p| {
                    p.bump();
                    let l = p.ident()?;
                    p.expect_p(Punct::Colon)?;
                    let t = p.ty_atom()?;
                    let value = if p.eat_p(Punct::Assign) { Some(p.expr()?) } else { None };
                    Ok((Some(l), t, value))
                })?
            } else {
                (None, self.ty_atom()?, None)
            };

            if self.at_p(Punct::Arrow) {
                self.arrow()?;
                params.push(ValParam { label, ty, default: default_value });
                continue;
            }

            if label.is_some() {
                return Err(());
            }

            return Ok(ValDef {
                is_unsafe: false,
                name,
                bounds,
                default,
                in_package: false,
                is_ignorable: false,
                receiver,
                listed_self,
                params,
                ret: ty,
                span: self.span_from(start),
            });
        }
    }

    /// The `{ log, sent }` of `&mut self { log, sent }`.
    fn fields_of_self(&mut self) -> PResult<Vec<String>> {
        self.expect_p(Punct::LBrace)?;
        let mut fields = vec![self.ident()?];

        while self.eat_p(Punct::Comma) && !self.at_p(Punct::RBrace) {
            fields.push(self.ident()?);
        }

        self.expect_p(Punct::RBrace)?;
        Ok(fields)
    }

    /// The `->` of a type, a node of its own.
    pub(super) fn arrow(&mut self) -> PResult<()> {
        self.node(NodeKind::TypeArrow, |p| p.expect_p(Punct::Arrow))?;

        // A type may go on under the line that ends in `->`.
        while self.kind() == K::Indent || (self.type_lines > 0 && self.kind() == K::Newline) {
            self.type_lines += usize::from(self.kind() == K::Indent);
            self.bump();
        }

        Ok(())
    }

    fn docs(&self, at: usize, attributes: &mut Vec<Attribute>) {
        let start = attributes.len();
        let mut end = self.src[..at].trim_end_matches([' ', '\t']).len();

        while let Some(before) = self.src[..end].strip_suffix('\n') {
            let line = before.rsplit('\n').next().unwrap_or_default();
            let text = line.trim_start();

            if !text.starts_with("///") {
                break;
            }

            let at = before.len() - text.len();
            attributes.push(Attribute { member: String::new(), is_doc: true, span: at..before.len() });
            end = before.len() - line.len();
        }

        attributes[start..].reverse();
    }

    /// What the docs above this place say.
    fn doc_text(&self, at: usize) -> String {
        let mut lines = Vec::new();
        self.docs(at, &mut lines);
        let text = |a: &Attribute| self.src[a.span.clone()].trim_start_matches('/').trim().to_string();
        lines.iter().map(text).collect::<Vec<_>>().join("\n")
    }

    pub(super) fn type_attributes(&self, out: &mut Vec<Stmt>, attributes: &mut Vec<Attribute>) {
        let mut above = Vec::new();

        while let Some(Stmt::Decl { kind: "attribute", span }) = out.last() {
            let text = &self.src[span.clone()];

            if text.starts_with("#[expect(") || text == "#[test]" {
                break;
            }

            above.push(Attribute { member: String::new(), is_doc: false, span: span.clone() });
            self.docs(span.start, &mut above);
            out.pop();
        }

        above.sort_by_key(|a| a.span.start);
        above.append(attributes);
        *attributes = above;
    }

    fn member_attributes(&mut self, attributes: &mut Vec<Attribute>) -> PResult<()> {
        loop {
            self.docs(self.peek().span.start, attributes);

            if !self.at_p(Punct::Hash) {
                return Ok(());
            }

            let start = self.peek().span.start;
            self.flat_node(NodeKind::Attribute, |p| p.skip_brackets_after_hash());
            attributes.push(Attribute { member: String::new(), is_doc: false, span: self.span_from(start) });

            if !self.peek().first_on_line && !self.at_line_end() {
                return self.error_here("put each attribute on its own line");
            }

            self.skip_newlines();
        }
    }

    pub(super) fn struct_item(&mut self, start: usize) -> PResult<Stmt> {
        let mut attributes = Vec::new();
        self.docs(start, &mut attributes);
        self.bump(); // struct
        let at = self.peek().span.start;
        let name = self.ident()?;
        let generics = self.generic_names()?;
        let whole = self.src[at..self.toks[self.pos - 1].span.end].to_string();
        let deriving = self.deriving()?;
        self.no_equals("struct");
        let braces = self.no_braces("struct", "`name: String`");
        let mut fields = Vec::new();
        self.lines(&whole, "field", |p| {
            let first = attributes.len();
            p.member_attributes(&mut attributes)?;
            p.node(NodeKind::Field, |p| {
                if p.field_of_others(&mut fields)? {
                    return Ok(());
                }

                let fname = p.ident()?;

                for a in &mut attributes[first..] {
                    a.member = fname.clone();
                }

                p.expect_p(Punct::Colon)?;
                fields.push((fname, p.ty()?));
                Ok(())
            })
        });
        self.end_of_braces(braces);
        Ok(Stmt::Struct(StructDef {
            name,
            generics,
            fields,
            deriving,
            attributes,
            is_distinct: false,
            is_c: false,
            span: self.span_from(start),
        }))
    }

    pub(super) fn enum_item(&mut self, start: usize) -> PResult<Stmt> {
        let mut attributes = Vec::new();
        self.docs(start, &mut attributes);
        self.bump(); // enum
        let at = self.peek().span.start;
        let name = self.ident()?;
        let generics = self.generic_names()?;
        let whole = self.src[at..self.toks[self.pos - 1].span.end].to_string();
        let deriving = self.deriving()?;
        self.no_equals("enum");
        let braces = self.no_braces("enum", "`| Red`");
        let mut variants = Vec::new();
        self.lines(&whole, "variant", |p| {
            let first = attributes.len();
            p.member_attributes(&mut attributes)?;
            p.flat_node(NodeKind::EnumVariant, |p| {
                let at = p.peek().span.clone();

                if p.kind() == K::Ident && is_upper(p.text()) {
                    let edits = vec![(at.start..at.start, "| ".to_string())];
                    p.mistake(at, "a variant starts with `|`", "write `| Rect f64 f64`", edits);
                } else {
                    p.expect_p(Punct::Pipe)?;
                }

                let vname = p.ident()?;

                for a in &mut attributes[first..] {
                    a.member = vname.clone();
                }

                let payload = if p.at_p(Punct::LBrace) {
                    VariantPayload::Record(p.record_field_types(&vname, &mut attributes)?)
                } else {
                    let (mut tys, mut commas, start) = (Vec::new(), Vec::new(), p.peek().span.start);

                    while !p.at_line_end() && !p.at_ident_text("from") {
                        tys.push(p.ty_atom()?);

                        if p.at_p(Punct::Comma) {
                            commas.push((p.bump().span, String::new()));
                        }
                    }

                    if !commas.is_empty() {
                        let message = "the types of a variant have no commas between them";
                        p.mistake(p.span_from(start), message, "write `| Rect f64 f64`", commas);
                    }

                    if tys.is_empty() {
                        VariantPayload::None
                    } else {
                        VariantPayload::Tuple(tys)
                    }
                };

                let from = p.at_ident_text("from");

                if from {
                    p.bump();
                }

                variants.push(VariantDef { name: vname, payload, from });
                Ok(())
            })
        });
        self.end_of_braces(braces);
        Ok(Stmt::Enum(EnumDef { name, generics, variants, attributes, deriving, span: self.span_from(start) }))
    }

    /// `enum Shape =`, as for a `let`.
    fn no_equals(&mut self, word: &str) {
        if !self.at_p(Punct::Assign) {
            return;
        }

        let before = self.src[..self.peek().span.start].trim_end().len();
        let equals = self.bump().span;
        let message = format!("a line with `{word}` has no `=` at its end");

        if self.at_line_end() || self.kind() == K::Indent {
            self.mistake(equals.clone(), &message, "leave it out", vec![(before..equals.end, String::new())]);
        } else {
            self.mistake(equals, &message, "leave it out, and put what comes next on lines of its own below", vec![]);
            self.rest_of_line();
        }
    }

    /// `struct Order:` and `struct Order { name: String }`.
    fn no_braces(&mut self, word: &str, line: &str) -> bool {
        if self.at_p(Punct::Colon) {
            let end = self.src[..self.peek().span.start].trim_end().len();
            self.leave_out_before_block(end, &format!("a line with `{word}`"));
        }

        if self.at_p(Punct::LBrace) {
            let brace = self.peek().span.clone();
            let a = if matches!(word, "enum" | "impl") { "an" } else { "a" };
            let message = format!("{a} `{word}` has no `{{ … }}`: its parts stand on the lines below");
            let help = format!("write each on a line of its own below, indented with two spaces: {line}");
            let edits = match word {
                "struct" | "enum" => self.parts_in_braces("", word == "enum"),
                _ => self.lay_out_braces(""),
            };
            let has_block = edits.is_some();
            self.mistake(brace, &message, &help, edits.unwrap_or_default());

            if has_block {
                self.bump();
            } else {
                self.skip_braces();
            }

            return has_block;
        }

        false
    }

    /// The `}` below what `no_braces` found.
    pub(super) fn end_of_braces(&mut self, is_there: bool) {
        if is_there && self.at_p(Punct::RBrace) {
            self.bump();
        }
    }

    /// Is the body of the function that starts at `start` there, but not the `=` before it?
    fn lacks_equals(&mut self, start: usize) -> bool {
        let after = self.toks.partition_point(|t| t.span.start <= start);
        let Some(line) = (after..=self.pos).find(|&i| self.toks[i].first_on_line) else { return false };
        let last = self.toks[line - 1].span.clone();
        let end = last.end;
        let header = self.src[start..end].trim_start_matches("let ").trim();
        self.mistake(
            start..end,
            "the first line of a function ends with `=`",
            &format!("write `let {header} =`"),
            vec![(end..end, " =".into())],
        );
        true
    }

    /// The lines of a `struct` or `enum` with this name, when it has any.
    pub(super) fn lines(&mut self, of: &str, what: &str, mut line: impl FnMut(&mut Self) -> PResult<()>) {
        if self.kind() != K::Indent {
            return;
        }

        self.bump();
        let mut first_function = None;
        let mut are_last = true;
        self.node(NodeKind::Block, |p| loop {
            p.skip_newlines();

            match p.kind() {
                K::Dedent => {
                    p.bump();
                    break;
                }
                K::Eof => break,
                K::Kw(Keyword::Let) => {
                    first_function.get_or_insert(p.peek().span.clone());
                    p.skip_line();
                    continue;
                }
                _ => are_last &= first_function.is_none(),
            }

            let r = line(p);

            if r.is_err() || !p.at_line_end() {
                if r.is_ok() {
                    let _ = p.error_here(format!("expected the end of the {what}"));
                }

                p.skip_line();
            }
        });

        if let Some(at) = first_function {
            let mut docs = Vec::new();
            self.docs(at.start, &mut docs);
            let first = docs.first().map_or(at.start, |doc| doc.span.start);
            let line = self.src[..first].rfind('\n').map_or(0, |i| i + 1);
            let edits = if are_last { vec![(line..line, format!("impl {of}\n"))] } else { Vec::new() };
            let help = format!("write `impl {of}` above them, at the start of a line");
            self.mistake(at, &format!("the functions of `{of}` go in an `impl`"), &help, edits);
        }
    }

    fn record_field_types(&mut self, variant: &str, attributes: &mut Vec<Attribute>) -> PResult<Vec<(String, Type)>> {
        self.expect_p(Punct::LBrace)?;
        let mut out = Vec::new();

        while !self.at_p(Punct::RBrace) {
            let first = attributes.len();
            self.member_attributes(attributes)?;
            let name = self.ident()?;

            for a in &mut attributes[first..] {
                a.member = format!("{variant}.{name}");
            }

            self.expect_p(Punct::Colon)?;
            let ty = self.ty()?;
            out.push((name, ty));

            if !self.eat_p(Punct::Comma) {
                break;
            }
        }

        self.expect_p(Punct::RBrace)?;
        Ok(out)
    }

    pub(super) fn item_block(&mut self) -> Vec<Stmt> {
        if self.kind() == K::Indent {
            self.bump();
            self.node(NodeKind::Block, |p| p.block_body())
        } else {
            Vec::new()
        }
    }

    pub(super) fn impl_item(&mut self, start: usize) -> PResult<Stmt> {
        self.bump(); // impl
        let generics_at = self.at_p(Punct::Lt).then(|| self.peek().span.start);
        let bounds = self.generic_params()?;
        let bounds_at = generics_at.map(|from| self.span_from(from));
        let first = self.ty()?;
        let (trait_name, ty) = if self.eat_kw(Keyword::For) { (Some(first), self.ty()?) } else { (None, first) };

        if let Some(at) = bounds_at.filter(|_| is_param_type(&ty, &bounds)) {
            let help = "write each type that has it, as in `impl Shout for bool`";
            self.mistake(at, "an `impl` is not for a type parameter", help, Vec::new());
        }

        let braces = self.no_braces("impl", "`let area &self = …`");
        self.no_equals("impl");
        let items = self.item_block();
        self.end_of_braces(braces);
        Ok(Stmt::Impl(ImplDef { trait_name, ty, bounds, items, span: self.span_from(start) }))
    }

    pub(super) fn trait_item(&mut self, start: usize) -> PResult<Stmt> {
        self.bump(); // trait
        let errors = self.errors.len();
        let name = self.ident()?;
        let generics_at = self.at_p(Punct::Lt).then(|| self.peek().span.start);
        self.generic_params()?;

        if let Some(from) = generics_at {
            let at = self.span_from(from);
            let help = "write `type Item` in it, and each `impl` says what it is: `type Item = u32`";
            self.mistake(at, "a trait has no type parameters", help, Vec::new());
        }

        let at = self.peek().span.clone();
        let Bound { traits: supers, items: given, .. } = self.trait_list()?;

        if !given.is_empty() {
            self.error(at.start..self.peek().span.start, "a trait can't give a type to a trait it builds on yet");
        }

        let braces = self.no_braces("trait", "`val area : &Self -> f64`");
        self.no_equals("trait");

        if self.errors.len() == errors && !self.at_line_end() && self.kind() != K::Indent {
            let _ = self.error_here("expected the end of the line");
        }

        while !self.at_line_end() && self.kind() != K::Indent {
            self.bump();
        }

        let items = self.item_block();
        self.end_of_braces(braces);
        Ok(Stmt::Trait(TraitDef { name, supers, items, span: self.span_from(start) }))
    }

    /// `extern "sqlite3" as Sqlite`, and what the program uses of that C library.
    pub(super) fn extern_item(&mut self, start: usize) -> PResult<Stmt> {
        self.bump(); // extern
        let library = self.bump();
        let parts = match self.literal(library.clone())? {
            ExprKind::Str(parts) => parts,
            _ => Vec::new(),
        };
        let [StrPart::Text(library)] = &parts[..] else {
            self.error(library.span, "this can't be the name of a C library");
            return Err(());
        };

        if !self.at_ident_text("as") {
            self.error_here("expected `as` and a name")?;
        }

        self.bump();
        let at = self.peek().span.clone();
        let name = self.ident()?;
        let span = self.span_from(start);

        if !is_upper(&name) {
            let mut rest = name.chars();
            let new = rest.next().into_iter().flat_map(char::to_uppercase).collect::<String>() + rest.as_str();
            let help = format!("write `{new}`, and call its functions with `{new}.…`");
            self.mistake(at.clone(), "the name after `as` starts with a capital letter", &help, vec![(at, new)]);
        }

        let items = self.item_block();
        Ok(Stmt::Extern(ExternDef { library: library.clone(), name, items, span }))
    }

    pub(super) fn const_item(&mut self, start: usize) -> PResult<Stmt> {
        let word = self.bump().span;
        let name = self.ident()?;
        let ty = if self.eat_p(Punct::Colon) { Some(self.node(NodeKind::Type, |p| p.ty())?) } else { None };
        self.expect_p(Punct::Assign)?;
        let from = self.peek().span.start;
        let value = self.expr_or_block();
        // A template text of JavaScript is no value yet, but it has places.
        let is_literal = !self.src[self.span_from(from)].contains('{')
            && value.as_ref().map_or(true, |value| {
                matches!(value.kind, ExprKind::Int(..) | ExprKind::Float(..) | ExprKind::Bool(_) | ExprKind::Str(_))
            });

        if let Some(consts) = self.consts.as_mut().filter(|_| !is_literal) {
            consts.push(word);
        }

        let value = value?;
        Ok(Stmt::Const { name, ty, value, span: self.span_from(start) })
    }

    pub(super) fn let_statement(&mut self) -> PResult<Stmt> {
        let word = |n: usize| self.peek_at(n).kind;
        let mut name = 1;

        while matches!(word(name), K::Kw(Keyword::Async | Keyword::Rec)) {
            name += 1;
        }

        let is_fn = word(name - 1) == K::Kw(Keyword::Rec) || self.function_ahead(name);
        self.node(if is_fn { NodeKind::Def } else { NodeKind::LetStmt }, |p| p.let_inner(is_fn))
    }

    pub(super) fn let_inner(&mut self, is_fn: bool) -> PResult<Stmt> {
        let start = self.peek().span.start;
        self.bump(); // let
        let word = self.peek().span.clone();
        let is_async = self.eat_kw(Keyword::Async);
        let rec = self.eat_kw(Keyword::Rec);

        if is_async && !is_fn {
            let end = self.peek().span.start;
            let help = "a value is made at once: `let page = await fetch url`";
            self.mistake(word.clone(), "only a function can be `async`", help, vec![(word.start..end, String::new())]);
        }

        let stmt = if is_fn {
            let mut fns = vec![self.fn_def(start, is_async)?];

            while self.newline_then(|k, _| k == K::Kw(Keyword::And)) {
                self.skip_newlines();
                let s = self.peek().span.start;
                fns.push(self.node(NodeKind::Binding, |p| {
                    p.bump(); // and
                    let is_async = p.eat_kw(Keyword::Async);
                    p.fn_def(s, is_async)
                })?);
            }

            Stmt::Fns { rec, fns }
        } else if self.at_exported_name() {
            let name = self.peek().span.clone();
            let mut small = self.text().to_string();
            small[..1].make_ascii_lowercase();
            let help = format!("write `{small}`, also where it is called");
            self.mistake(name, "the name of a function starts with a small letter", &help, Vec::new());
            Stmt::Fns { rec, fns: vec![self.fn_def(start, is_async)?] }
        } else {
            let from = self.peek().span.start;
            let mutable = self.eat_mut();
            let errors = self.errors.len();
            let mut pat = self.node(NodeKind::Pattern, |p| p.pattern_without_commas())?;
            self.types_behind(&pat, errors);

            if mutable {
                let PatKind::Bind { mutable, .. } = &mut pat.kind else {
                    self.error(pat.span, "`mut` goes before a single name");
                    return Err(());
                };
                let is_twice = std::mem::replace(mutable, true);
                pat.span.start = from;

                if is_twice {
                    self.mistake(pat.span.clone(), MUT_TWICE, "leave one out", Vec::new());
                }
            }

            let ty = self.annotation()?;

            if let Some(value) = self.value_that_comes_later(&mut pat, &ty) {
                return Ok(Stmt::Let { pat, ty, value, else_: None, span: self.span_from(start) });
            }

            if self.at_line_end() {
                let value = self.missing("expected `=`")?;
                return Ok(Stmt::Let { pat, ty, value, else_: None, span: self.span_from(start) });
            }

            self.expect_p(Punct::Assign)?;
            // `let Ok x = try f y else fail …`: a pattern that can fail
            // claims the `else`.
            let taken = self.else_taken || can_fail(&pat);
            let value = self.with_else_taken(taken, |p| p.expr_or_block())?;
            let value = self.several_values(value);

            let else_ = if !self.else_taken && self.eat_kw(Keyword::Else) {
                Some(keep_next(self.expr_or_block()?))
            } else {
                None
            };

            Stmt::Let { pat, ty, value, else_, span: self.span_from(start) }
        };

        // `let … in` and its body: the binding's scope ends with the body.
        if self.eat_kw(Keyword::In) {
            if self.kind() != K::Indent && self.at_line_end() {
                self.node(NodeKind::InBody, |_| ());
                return Ok(stmt);
            }

            let body = self.node(NodeKind::InBody, |p| p.expr_or_block())?;
            let mut stmts = vec![stmt];

            match body.kind {
                ExprKind::Block(more) => stmts.extend(more),
                _ => stmts.push(Stmt::Expr(body)),
            }

            return Ok(Stmt::Expr(Expr { kind: ExprKind::Block(stmts), span: self.span_from(start) }));
        }

        Ok(stmt)
    }

    /// `Clamp (x: i64)`, a function as Go names it. `Some (x, y)` is a pattern.
    fn at_exported_name(&self) -> bool {
        let is_group = self.peek_at(1).kind == K::P(Punct::LParen);
        let (name, sign) = (self.peek_at(2).kind, self.peek_at(3).kind);
        let has_type = name == K::Ident && sign == K::P(Punct::Colon);
        let has_none = name == K::P(Punct::RParen) && matches!(sign, K::P(Punct::Assign | Punct::Colon));
        let is_name = self.kind() == K::Ident && self.text().starts_with(|c: char| c.is_ascii_uppercase());
        is_name && is_group && (has_type || has_none) && !matches!(self.text(), "Some" | "Ok" | "Err")
    }

    /// `: Type`, when there is one.
    pub(super) fn annotation(&mut self) -> PResult<Option<Type>> {
        if !self.eat_p(Punct::Colon) {
            return Ok(None);
        }

        if self.is_cut_off() {
            self.missing("expected a type")?;
            return Ok(None);
        }

        self.node(NodeKind::TypeAnnot, |p| p.ty()).map(Some)
    }

    /// Does a function definition start `n` tokens from here? A lower-case
    /// name followed by parameters (not `=` or `:`) is one.
    pub(super) fn function_ahead(&self, n: usize) -> bool {
        let t = self.peek_at(n);

        if t.kind != K::Ident {
            return false;
        }

        let name = self.text_of(t);

        if is_upper(name) || name == "_" || self.path_of_type_ahead(n) {
            return false;
        }

        let next = self.peek_at(n + 1);
        !matches!(next.kind, K::P(Punct::Assign | Punct::Colon | Punct::Comma))
            && !(next.kind == K::P(Punct::Lt) && !next.touches)
    }

    pub(super) fn empty_function(&self, name: String, bounds: Vec<Bound>, body: Expr) -> FnDef {
        FnDef {
            is_unsafe: false,
            is_async: false,
            name,
            generics: bounds.iter().map(|b| b.param.clone()).collect(),
            receiver: None,
            unit_param: false,
            params: Vec::new(),
            ret: None,
            span: body.span.clone(),
            body,
            bounds,
            listed_self: None,
            is_ignorable: false,
            walks: Vec::new(),
            docs: Vec::new(),
            is_c: false,
            is_const: false,
        }
    }

    pub(super) fn fn_def(&mut self, start: usize, is_async: bool) -> PResult<FnDef> {
        let (name, bounds) = self.node(NodeKind::DefName, |p| {
            let name = p.ident()?;
            let bounds = if p.at_p(Punct::Lt) && p.peek().touches { p.generic_params()? } else { Vec::new() };
            Ok((name, bounds))
        })?;
        let nothing = Expr { kind: ExprKind::Todo, span: start..start };
        let mut def = FnDef { is_async, ..self.empty_function(name, bounds, nothing) };
        let is_main = def.name == "main";
        let mut units = Vec::new();

        if is_main {
            def.docs.push(self.doc_text(start));
        }

        loop {
            let param = self.peek().span.start;
            let at = usize::from(self.at_p(Punct::Amp)) + usize::from(self.peek_at(1).kind == K::Kw(Keyword::Mut));
            let is_self = self.peek_at(at).kind == K::Ident && self.text_of(self.peek_at(at)) == "self";

            if is_self && (def.receiver.is_some() || !def.params.is_empty()) {
                self.error_here("`self` comes before the other parameters")?;
            }

            match self.kind() {
                K::P(Punct::Assign | Punct::Colon) => break,
                K::P(Punct::LBrace) if self.is_block_in_braces() => break,
                K::P(Punct::Arrow) => {
                    def.ret = Some(self.arrow_result()?);
                    break;
                }
                K::P(Punct::Amp | Punct::DoubleAmp) => self.node(NodeKind::Receiver, |p| p.borrowed_param(&mut def))?,
                K::Ident if self.text() == "self" => {
                    self.node(NodeKind::Param, |p| p.bump());
                    def.receiver = Some(Receiver::Value);
                }
                K::P(Punct::Tilde) => self.flat_node(NodeKind::LabeledParam, |p| p.labelled_param(&mut def))?,
                // `(~top = 10)`, a label with a default.
                K::P(Punct::LParen) if self.peek_at(1).kind == K::P(Punct::Tilde) => {
                    self.flat_node(NodeKind::Params, |p| p.labelled_param(&mut def))?
                }
                K::P(Punct::LParen) => match self.flat_node(NodeKind::Params, |p| p.pattern_group())? {
                    Some((pat, ty)) => def.params.push(Param { pat, label: None, default: None, ty }),
                    None => units.push(self.span_from(param)),
                },
                K::Ident | K::P(Punct::LBrace | Punct::LBracket) | K::Kw(Keyword::Mut) => {
                    let pat = self.node(NodeKind::Param, |p| p.pattern_atom())?;
                    def.params.push(Param { pat, label: None, default: None, ty: None });
                }
                _ if self.lacks_equals(start) => return Err(()),
                _ if self.at_line_end() => {
                    self.missing("expected a parameter or `=`")?;
                    def.span = self.span_from(start);
                    return Ok(def);
                }
                _ if self.at_word_as_name() => self.error_here("expected a name")?,
                _ => self.error_here("expected a parameter or `=`")?,
            }

            if is_main && def.docs.len() == def.params.len() {
                let mut docs = self.doc_text(param);
                let default = def.params.last().and_then(|p| p.default.as_ref());
                let default = default.map(|d| without_type(&self.src[d.span.clone()]));

                // `false` and `None` are what everyone expects without the flag.
                if let Some(text) = default.filter(|t| !["false", "None"].contains(t) && !t.contains('\n')) {
                    docs = format!("{docs} [default: {text}]").trim_start().to_string();
                }

                def.docs.push(docs);
            }
        }

        let is_alone = def.params.is_empty() && def.receiver.is_none();
        def.unit_param = is_alone && !units.is_empty();
        self.one_unit(units, is_alone);

        if def.ret.is_none() {
            def.ret = self.annotation()?;
        }

        // `-> u32 =` and `: u32 =` are followed by the body already.
        let is_before_equals = self.toks[self.pos - 1].kind != K::P(Punct::Assign);

        if is_before_equals && self.at_p(Punct::LBrace) {
            let help = "write `let name (n: u32) : u32 =`, and indent the lines below it";
            let message = "the lines of a function stand below a `=`, not in `{ … }`";
            def.body = self.node(NodeKind::DefBody, |p| p.block_in_braces("=", message, help))?;
            def.span = self.span_from(start);
            return Ok(def);
        }

        if is_before_equals {
            if (self.at_line_end() || self.peek().first_on_line) && self.lacks_equals(start) {
                return Err(());
            }

            if self.at_line_end() {
                self.missing("expected `=`")?;
                def.span = self.span_from(start);
                return Ok(def);
            }

            self.expect_p(Punct::Assign)?;

            // `let f (n: u32) : u32 =>`
            if self.at_p(Punct::Gt) && self.peek().touches {
                let end = self.bump().span;
                let edits = vec![(end.clone(), String::new())];
                let message = "the body of a function stands behind a `=`, not a `=>`";
                self.mistake(end.start - 1..end.end, message, "write `=`", edits);
            }
        }

        def.body = self.node(NodeKind::DefBody, |p| p.expr_or_block())?;
        def.span = self.span_from(start);
        Ok(def)
    }

    /// `let main () {`, and not a parameter such as `{ name, age }`.
    fn is_block_in_braces(&self) -> bool {
        self.closing_brace().is_some() && (self.peek_at(1).first_on_line || !self.at_fields())
    }

    /// `-> int:` and `-> i32 =`, up to the body.
    fn arrow_result(&mut self) -> PResult<Type> {
        let arrow = self.bump().span;
        let ty = self.ty()?;
        let end = self.span_from(arrow.end).end;
        let mut edits = vec![(arrow.clone(), ":".to_string())];

        if self.at_p(Punct::LBrace) {
            let help = format!("write `: {}`", self.src[arrow.end..end].trim());
            self.mistake(arrow, ARROW, &help, edits);
            return Ok(ty);
        }

        let has_colon = self.at_p(Punct::Colon) && self.peek_at(1).first_on_line;

        if has_colon {
            edits.push((end..self.peek().span.end, " =".into()));
        }

        let help = format!("write `: {} =`", self.src[arrow.end..end].trim());
        self.mistake(arrow, ARROW, &help, edits);

        // Without a `=`, the lines below are no block.
        if has_colon {
            return Err(());
        }

        self.expect_p(Punct::Assign)?;
        Ok(ty)
    }

    /// `&self`, `&mut self`, or a borrowed pattern.
    pub(super) fn borrowed_param(&mut self, def: &mut FnDef) -> PResult<()> {
        let mutable = self.peek_at(1).kind == K::Kw(Keyword::Mut);
        let name = self.peek_at(1 + usize::from(mutable));

        if name.kind == K::Ident && self.text_of(name) == "self" {
            (0..2 + usize::from(mutable)).for_each(|_| drop(self.bump()));
            def.receiver = Some(if mutable { Receiver::RefMut } else { Receiver::Ref });
        } else {
            self.idle_borrow_of_param();
            let pat = self.pattern_atom()?;
            def.params.push(Param { pat, label: None, default: None, ty: None });
        }

        Ok(())
    }

    /// `~name`, `~(top = 10)` or `(~top = 10)`.
    pub(super) fn labelled_param(&mut self, def: &mut FnDef) -> PResult<()> {
        let start = self.peek().span.start;
        let grouped = self.eat_p(Punct::LParen);
        self.bump(); // ~
        let grouped = grouped || self.eat_p(Punct::LParen);
        let mut span = self.peek().span.clone();
        let label = self.ident()?;
        let (mut ty, mut default) = (None, None);

        if grouped {
            ty = if self.eat_p(Punct::Colon) { Some(self.ty()?) } else { None };
            default = if self.eat_p(Punct::Assign) { Some(self.expr()?) } else { None };
            self.expect_p(Punct::RParen)?;
            span = self.span_from(start);
        }

        let pat = Pat { kind: PatKind::Bind { name: label.clone(), mutable: false }, span };
        def.params.push(Param { pat, label: Some(label), default, ty });
        Ok(())
    }

    /// `()` says that a function has no parameters, so it stands alone and once.
    pub(super) fn one_unit(&mut self, units: Vec<Span>, is_alone: bool) {
        let (message, help) = match is_alone {
            true => ("`()` stands here twice", "leave one out"),
            false => ("`()` does nothing beside a parameter", "leave it out: it says that there are no parameters"),
        };

        for unit in units.into_iter().skip(usize::from(is_alone)) {
            let start = self.src[..unit.start].trim_end().len();
            let edits = vec![(start..unit.end, String::new())];
            self.mistake(unit, message, help, edits);
        }
    }

    /// `(a: u32, b: u32)` can mean two parameters or a tuple. Each of the `types` starts
    /// with its `:`.
    fn types_in_tuple(&mut self, start: usize, items: &[Pat], types: &[Option<Span>]) {
        if types.iter().all(Option::is_none) {
            return;
        }

        let code = |span: &Span| self.src[span.clone()].split_whitespace().collect::<Vec<_>>().join(" ");
        let type_of = |t: &Option<Span>| {
            t.as_ref().map_or("_".to_string(), |t| code(t).trim_start_matches([' ', ':']).to_string())
        };
        let needs_none = |p: &Pat| matches!(p.kind, PatKind::Bind { .. } | PatKind::Wild | PatKind::Tuple(_));

        let alone = items.iter().zip(types).map(|(p, t)| match t {
            None if needs_none(p) => code(&p.span),
            None => format!("({})", code(&p.span)),
            Some(t) => format!("({}{})", code(&p.span), code(t)),
        });
        let alone = alone.collect::<Vec<_>>().join(" ");
        let range = start..self.peek().span.end;

        if items.len() == 1 {
            self.mistake(range, "a single parameter has no comma", &format!("write `{alone}`"), Vec::new());
            return;
        }

        let names = items.iter().map(|p| code(&p.span)).collect::<Vec<_>>().join(", ");
        let types = types.iter().map(type_of).collect::<Vec<_>>().join(", ");
        let help = format!("write `{alone}` for {} parameters, or `(({names}): ({types}))` for a tuple", items.len());
        self.mistake(range, "the parts of a tuple can't have types of their own", &help, Vec::new());
    }

    /// A pattern in parentheses and its type, or `()`.
    pub(super) fn pattern_group(&mut self) -> PResult<Option<(Pat, Option<Type>)>> {
        let start = self.peek().span.start;
        self.bump(); // (
        if self.eat_p(Punct::RParen) {
            return Ok(None);
        }

        if self.at_param_of_c() {
            return self.lone_param_of_c(start);
        }

        self.idle_borrow_of_param();
        let mut pat = self.pattern()?;
        let mut ty = self.annotation()?;

        if self.at_p(Punct::Comma) {
            let mut types = vec![ty.take().map(|_| self.span_from(pat.span.end))];
            let mut items = vec![pat];

            while self.eat_p(Punct::Comma) && !self.at_p(Punct::RParen) {
                let item = self.pattern()?;
                types.push(self.annotation()?.map(|_| self.span_from(item.span.end)));
                items.push(item);
            }

            self.types_in_tuple(start, &items, &types);
            pat = Pat { kind: PatKind::Tuple(items), span: start..self.peek().span.end };
        }

        self.expect_p(Punct::RParen)?;
        Ok(Some((pat, ty)))
    }
}

/// The `1` of `1u32`: whoever starts the program writes only that.
fn without_type(text: &str) -> &str {
    let is_number = text.trim_start_matches('-').starts_with(|c: char| c.is_ascii_digit()) && !text.contains('x');
    let of = crate::ast::NUMBER_TYPES.iter().find_map(|t| text.strip_suffix(t)).filter(|_| is_number);
    of.map_or(text, |number| number.trim_end_matches('_'))
}

/// `impl<T> Shout for T`: the type it is for is one of its own parameters, not a type.
fn is_param_type(ty: &Type, bounds: &[Bound]) -> bool {
    matches!(ty, Type::Path { segments, args } if args.is_empty() && segments.len() == 1 && bounds.iter().any(|b| b.param == segments[0]))
}
