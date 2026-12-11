//! Reads a SCIP index (made by `rust-analyzer scip`) so call sites resolve
//! exactly: rust-analyzer's name resolution and type inference say which
//! function a path or method call refers to. Without an index, `fnreach` resolves
//! paths syntactically and links method calls to every crate method with that
//! name.
//!
//! Only the parts of the SCIP protobuf schema that `fnreach` needs are decoded:
//! documents, their occurrences, and symbol relationships.

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

/// Symbol role bit for a definition occurrence.
const ROLE_DEFINITION: u64 = 1;

pub type Sym = u32;

#[derive(Default)]
pub struct Index {
    /// Document paths as recorded, relative to the indexed project, `/`-separated.
    pub files: Vec<String>,
    /// (file index, 1-based line) -> occurrences on that line: (0-based column, symbol).
    occ: HashMap<(usize, usize), Vec<(usize, Sym)>>,
    /// Where each symbol is defined: (file index, 1-based line). rust-analyzer
    /// gives several items one symbol (two `From` impls for a type are both
    /// `impl#[Type]from().`), so a symbol can have several definitions.
    defs: HashMap<Sym, Vec<(usize, usize)>>,
    /// Trait method symbol -> symbols that implement it.
    impls: HashMap<Sym, Vec<Sym>>,
    names: Vec<String>,
    ids: HashMap<String, Sym>,
    /// Declared types of fields, parameters and statics, from rust-analyzer's hover text:
    /// `path_source: RefCell<Option<RecursivePathSource<'gctx>>>`.
    decls: HashMap<Sym, String>,
    /// The same for locals, which share one symbol: by (file, line, column) of each occurrence.
    local_decls: HashMap<(usize, usize, usize), String>,
    /// For files that changed since the index was made: the hunks of `git diff -U0` from the
    /// indexed version to the analyzed one, so a line is looked up where it was when indexed.
    line_map: HashMap<usize, Vec<Hunk>>,
    /// Which index file this is (its path, size and time), for caches of what was made with
    /// it. None once lines are mapped (`set_line_map`): then lookups depend on more than the file.
    pub ident: Option<String>,
}

/// One hunk of `git diff -U0`: (old start, old length, new start, new length).
pub type Hunk = (usize, usize, usize, usize);

impl Index {
    pub fn load(path: &Path) -> Result<Index, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut ix = Index::decode(&bytes).map_err(|e| format!("{}: not a SCIP index: {e}", path.display()))?;
        let made = std::fs::metadata(path).and_then(|m| m.modified()).ok();
        ix.ident = Some(crate::hash::hash_str(&format!("{}|{}|{made:?}", std::path::absolute(path).unwrap_or_default().display(), bytes.len())));
        Ok(ix)
    }

    fn decode(bytes: &[u8]) -> Result<Index, String> {
        let mut ix = Index::default();
        let mut r = Reader::new(bytes);
        while let Some((field, v)) = r.next()? {
            match (field, v) {
                (2, Val::Bytes(doc)) => ix.document(doc)?,
                (3, Val::Bytes(info)) => ix.symbol_info(info)?,
                _ => {}
            }
        }
        Ok(ix)
    }

    fn intern(&mut self, s: &str) -> Sym {
        if let Some(&i) = self.ids.get(s) {
            return i;
        }
        let i = self.names.len() as Sym;
        self.names.push(s.to_string());
        self.ids.insert(s.to_string(), i);
        i
    }

    fn document(&mut self, b: &[u8]) -> Result<(), String> {
        let mut path = String::new();
        let mut occs: Vec<&[u8]> = vec![];
        let mut infos: Vec<&[u8]> = vec![];
        let mut locals: HashMap<String, String> = HashMap::new();
        let mut r = Reader::new(b);
        while let Some((field, v)) = r.next()? {
            match (field, v) {
                (1, Val::Bytes(p)) => path = String::from_utf8_lossy(p).replace('\\', "/"),
                (2, Val::Bytes(o)) => occs.push(o),
                (3, Val::Bytes(s)) => infos.push(s),
                _ => {}
            }
        }
        let file = self.files.len();
        self.files.push(path);
        for s in &infos {
            if let Some((sym, decl)) = info_decl(s)? {
                if sym.starts_with("local ") {
                    locals.insert(sym.to_string(), decl);
                }
            }
        }
        for o in occs {
            let mut range: Vec<u64> = vec![];
            let mut symbol = "";
            let mut roles = 0;
            let mut r = Reader::new(o);
            while let Some((field, v)) = r.next()? {
                match (field, v) {
                    (1, Val::Bytes(packed)) => {
                        let mut p = Reader::new(packed);
                        while !p.done() {
                            range.push(p.varint()?);
                        }
                    }
                    (1, Val::Varint(n)) => range.push(n),
                    (2, Val::Bytes(s)) => symbol = std::str::from_utf8(s).map_err(|e| e.to_string())?,
                    (3, Val::Varint(n)) => roles = n,
                    _ => {}
                }
            }
            if symbol.is_empty() || range.len() < 3 {
                continue;
            }
            // Locals all share one symbol: what matters is that the name is a local
            // binding, so it is not looked up as an item.
            let sym = self.intern(if symbol.starts_with("local ") { "local" } else { symbol });
            let (line, col) = (range[0] as usize + 1, range[1] as usize);
            if let Some(d) = locals.get(symbol) {
                self.local_decls.insert((file, line, col), d.clone());
            }
            self.occ.entry((file, line)).or_default().push((col, sym));
            if roles & ROLE_DEFINITION != 0 {
                self.defs.entry(sym).or_default().push((file, line));
            }
        }
        for s in infos {
            self.symbol_info(s)?;
        }
        Ok(())
    }

    fn symbol_info(&mut self, b: &[u8]) -> Result<(), String> {
        if let Some((sym, decl)) = info_decl(b)? {
            if !sym.starts_with("local ") {
                let me = self.intern(sym);
                self.decls.entry(me).or_insert(decl);
            }
        }
        let mut symbol = "";
        let mut implemented: Vec<&str> = vec![];
        let mut r = Reader::new(b);
        while let Some((field, v)) = r.next()? {
            match (field, v) {
                (1, Val::Bytes(s)) => symbol = std::str::from_utf8(s).map_err(|e| e.to_string())?,
                (4, Val::Bytes(rel)) => {
                    let (mut target, mut is_impl) = ("", false);
                    let mut rr = Reader::new(rel);
                    while let Some((f, v)) = rr.next()? {
                        match (f, v) {
                            (1, Val::Bytes(s)) => target = std::str::from_utf8(s).map_err(|e| e.to_string())?,
                            (3, Val::Varint(n)) => is_impl = n != 0,
                            _ => {}
                        }
                    }
                    if is_impl && !target.is_empty() {
                        implemented.push(target);
                    }
                }
                _ => {}
            }
        }
        if symbol.is_empty() || implemented.is_empty() {
            return Ok(());
        }
        let me = self.intern(symbol);
        for t in implemented {
            let t = self.intern(t);
            self.impls.entry(t).or_default().push(me);
        }
        Ok(())
    }

    /// The index of the document for a file `fnreach` knows by its path relative
    /// to the crate root. The index may have been made from a workspace root,
    /// so a document whose path ends in `/<rel>` matches too.
    /// Look lines up through `git diff -U0` hunks, from the version the index was made of to
    /// the version being analyzed, keyed by crate-relative path. Lines inside a hunk are not in
    /// the index (they resolve by name, as code without an index does). Replaces earlier maps.
    pub fn set_line_map(&mut self, hunks: &BTreeMap<String, Vec<Hunk>>) {
        self.line_map.clear();
        for (rel, h) in hunks {
            if let Some(f) = self.file_index(rel) {
                self.line_map.insert(f, h.clone());
            }
        }
        if !self.line_map.is_empty() {
            self.ident = None;
        }
    }

    /// The indexed line for `line` of the analyzed file, or None if that line changed.
    fn remap(&self, file: usize, line: usize) -> Option<usize> {
        let Some(hunks) = self.line_map.get(&file) else { return Some(line) };
        let mut off: isize = 0;
        for &(_, ol, ns, nl) in hunks {
            // With no new lines, a hunk is a deletion after new line `ns`.
            let (b, e) = if nl > 0 { (ns, ns + nl) } else { (ns + 1, ns + 1) };
            if line < b {
                break;
            }
            if line < e {
                return None;
            }
            off += ol as isize - nl as isize;
        }
        Some((line as isize + off) as usize)
    }

    /// Whether `s` is defined at `line` of `file` (a line of the analyzed version).
    pub fn defined_at(&self, s: Sym, file: usize, line: usize) -> bool {
        self.remap(file, line).is_some_and(|l| self.defs(s).contains(&(file, l)))
    }

    pub fn file_index(&self, rel: &str) -> Option<usize> {
        let rel = rel.replace('\\', "/");
        let suffix = format!("/{rel}");
        self.files.iter().position(|f| *f == rel).or_else(|| self.files.iter().position(|f| f.ends_with(&suffix)))
    }

    /// The symbol at a position. Columns can disagree when a line has
    /// non-ASCII text (SCIP may count UTF-16 units), so if nothing starts at
    /// `col`, a single symbol on the line whose name is `name` is accepted.
    pub fn at(&self, file: usize, line: usize, col: usize, name: &str) -> Option<Sym> {
        let line = self.remap(file, line)?;
        self.at_indexed(file, line, col, name)
    }

    fn at_indexed(&self, file: usize, line: usize, col: usize, name: &str) -> Option<Sym> {
        let on_line = self.occ.get(&(file, line))?;
        if let Some(&(_, s)) = on_line.iter().find(|(c, _)| *c == col) {
            return Some(s);
        }
        let mut named = on_line.iter().map(|&(_, s)| s).filter(|&s| self.name(s) == name);
        let first = named.next()?;
        named.all(|s| s == first).then_some(first)
    }

    /// The declared type of the field, parameter, static or local named `name` at a position,
    /// as `name: Type`, when rust-analyzer recorded one.
    pub fn decl(&self, file: usize, line: usize, col: usize, name: &str) -> Option<&str> {
        let line = self.remap(file, line)?;
        if let Some(d) = self.local_decls.get(&(file, line, col)) {
            return Some(d);
        }
        if let Some(s) = self.at_indexed(file, line, col, name) {
            if let Some(d) = self.decls.get(&s) {
                return Some(d);
            }
        }
        // Columns can disagree on non-ASCII lines: one local on the line with that name.
        let prefix = format!("{name}: ");
        let mut on_line = self
            .local_decls
            .iter()
            .filter(|((f, l, _), d)| *f == file && *l == line && d.starts_with(&prefix))
            .map(|(_, d)| d.as_str());
        let first = on_line.next()?;
        on_line.next().is_none().then_some(first)
    }

    /// Where a symbol is defined, if the definition is in the index.
    pub fn defs(&self, s: Sym) -> &[(usize, usize)] {
        self.defs.get(&s).map_or(&[], Vec::as_slice)
    }

    pub fn implementations(&self, s: Sym) -> &[Sym] {
        self.impls.get(&s).map_or(&[], Vec::as_slice)
    }

    /// Is this a local binding (a variable, parameter or `self`)?
    pub fn is_local(&self, s: Sym) -> bool {
        self.symbol(s) == "local"
    }

    pub fn symbol(&self, s: Sym) -> &str {
        &self.names[s as usize]
    }

    /// The last name in a symbol: `command` for `... executor/Executor#command().`.
    pub fn name(&self, s: Sym) -> String {
        descriptors(self.symbol(s)).last().map(|d| d.name.clone()).unwrap_or_default()
    }

    /// The name of the type or trait a method symbol belongs to.
    pub fn owner(&self, s: Sym) -> Option<String> {
        let ds = descriptors(self.symbol(s));
        let n = ds.len();
        (n >= 2 && ds[n - 2].kind == '#').then(|| ds[n - 2].name.clone())
    }

    /// A Rust path for a symbol, package name first, with `core`/`alloc`
    /// shown as `std`: `std::process::Command::status`.
    pub fn path(&self, s: Sym) -> Option<String> {
        let sym = self.symbol(s);
        if sym == "local" {
            return None;
        }
        let mut parts = sym.splitn(5, ' ');
        let (_scheme, _manager, package, _version) = (parts.next()?, parts.next()?, parts.next()?, parts.next()?);
        let rest = parts.next()?;
        let package = match package {
            "core" | "alloc" => "std",
            p => p,
        };
        let mut segs = vec![package.replace('-', "_")];
        segs.extend(descriptors(rest).into_iter().map(|d| d.name));
        Some(segs.join("::"))
    }
}

#[derive(Debug, PartialEq)]
struct Descriptor {
    name: String,
    /// `/` namespace, `#` type, `.` term, `(` method, `!` macro.
    kind: char,
}

/// The descriptors of a symbol, skipping type parameters and parameters.
/// An impl block, `impl#[Type][Trait]`, is shown as its type.
fn descriptors(sym: &str) -> Vec<Descriptor> {
    let s = if sym.starts_with("local ") { "" } else { sym.splitn(5, ' ').nth(4).unwrap_or(sym) };
    let cs: Vec<char> = s.chars().collect();
    let mut out: Vec<Descriptor> = vec![];
    let mut i = 0;
    let read_name = |i: &mut usize| -> String {
        let mut n = String::new();
        if cs.get(*i) == Some(&'`') {
            *i += 1;
            while *i < cs.len() {
                if cs[*i] == '`' {
                    if cs.get(*i + 1) == Some(&'`') {
                        n.push('`');
                        *i += 2;
                        continue;
                    }
                    *i += 1;
                    break;
                }
                n.push(cs[*i]);
                *i += 1;
            }
        } else {
            while *i < cs.len() && (cs[*i].is_alphanumeric() || "_+-$".contains(cs[*i])) {
                n.push(cs[*i]);
                *i += 1;
            }
        }
        n
    };
    while i < cs.len() {
        match cs[i] {
            '[' | '(' => {
                // Type parameter `[T]`, parameter `(x)`, or an impl's `[Type]`.
                let close = if cs[i] == '[' { ']' } else { ')' };
                let open = cs[i];
                i += 1;
                let n = read_name(&mut i);
                while i < cs.len() && cs[i] != close {
                    i += 1;
                }
                i += 1;
                if open == '[' && out.last().is_some_and(|d| d.name == "impl" && d.kind == '#') {
                    // `impl#[Type]`: the first bracket names the type.
                    out.pop();
                    let ty = n.split('<').next().unwrap_or(&n).trim().to_string();
                    out.push(Descriptor { name: ty, kind: '#' });
                    // Skip `[Trait]` if present.
                    if cs.get(i) == Some(&'[') {
                        while i < cs.len() && cs[i] != ']' {
                            i += 1;
                        }
                        i += 1;
                    }
                }
            }
            _ => {
                let n = read_name(&mut i);
                let Some(&c) = cs.get(i) else {
                    if !n.is_empty() {
                        out.push(Descriptor { name: n, kind: '.' });
                    }
                    break;
                };
                i += 1;
                let kind = match c {
                    '(' => {
                        // Method `name(disambiguator).`
                        while i < cs.len() && cs[i] != ')' {
                            i += 1;
                        }
                        i += 2;
                        '('
                    }
                    ':' => '.',
                    other => other,
                };
                if n.is_empty() {
                    continue;
                }
                out.push(Descriptor { name: n, kind });
            }
        }
    }
    out
}

enum Val<'a> {
    Varint(u64),
    Bytes(&'a [u8]),
    Fixed,
}

/// A `SymbolInformation`'s symbol and, if its hover text declares a value (`name: Type`, as
/// for fields, parameters, statics and locals), that declaration.
fn info_decl(b: &[u8]) -> Result<Option<(&str, String)>, String> {
    let mut symbol = "";
    let mut texts: Vec<&[u8]> = vec![];
    let mut r = Reader::new(b);
    while let Some((field, v)) = r.next()? {
        match (field, v) {
            (1, Val::Bytes(s)) => symbol = std::str::from_utf8(s).map_err(|e| e.to_string())?,
            (3, Val::Bytes(d)) => texts.push(d),
            // signature_documentation: a Document whose `text` is field 5
            (7, Val::Bytes(doc)) => {
                let mut rr = Reader::new(doc);
                while let Some((f, v)) = rr.next()? {
                    if let (5, Val::Bytes(t)) = (f, v) {
                        texts.push(t);
                    }
                }
            }
            _ => {}
        }
    }
    if symbol.is_empty() {
        return Ok(None);
    }
    for t in texts {
        if let Some(d) = decl_line(&String::from_utf8_lossy(t)) {
            return Ok(Some((symbol, d)));
        }
    }
    Ok(None)
}

/// `name: Type` from hover text (a fenced `rust` block whose first line is
/// `pub(crate) path_source: Foo`), or None if the text does not declare a value (a function,
/// a type, a module).
fn decl_line(text: &str) -> Option<String> {
    let line = text.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with("```") && !l.starts_with("// "))?;
    let mut rest = line;
    for p in ["pub(crate) ", "pub(super) ", "pub ", "static ", "const ", "let ", "mut ", "ref "] {
        rest = rest.strip_prefix(p).unwrap_or(rest);
    }
    let rest = rest.strip_prefix("mut ").unwrap_or(rest);
    let (name, ty) = rest.split_once(": ")?;
    let ok = !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_') && !ty.trim().is_empty();
    ok.then(|| {
        let d = format!("{name}: {}", ty.trim().trim_end_matches([';', ',']));
        if d.chars().count() > 160 { d.chars().take(157).collect::<String>() + "..." } else { d }
    })
}

/// A protobuf wire-format reader.
struct Reader<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> Reader<'a> {
    fn new(b: &'a [u8]) -> Self {
        Reader { b, i: 0 }
    }

    fn done(&self) -> bool {
        self.i >= self.b.len()
    }

    fn varint(&mut self) -> Result<u64, String> {
        let mut v = 0u64;
        for shift in (0..64).step_by(7) {
            let &byte = self.b.get(self.i).ok_or("truncated varint")?;
            self.i += 1;
            v |= ((byte & 0x7f) as u64) << shift;
            if byte & 0x80 == 0 {
                return Ok(v);
            }
        }
        Err("varint too long".into())
    }

    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self.i.checked_add(n).filter(|&e| e <= self.b.len()).ok_or("truncated field")?;
        let s = &self.b[self.i..end];
        self.i = end;
        Ok(s)
    }

    fn next(&mut self) -> Result<Option<(u32, Val<'a>)>, String> {
        if self.done() {
            return Ok(None);
        }
        let key = self.varint()?;
        let field = (key >> 3) as u32;
        let v = match key & 7 {
            0 => Val::Varint(self.varint()?),
            1 => {
                self.take(8)?;
                Val::Fixed
            }
            2 => {
                let n = self.varint()? as usize;
                Val::Bytes(self.take(n)?)
            }
            5 => {
                self.take(4)?;
                Val::Fixed
            }
            w => return Err(format!("unsupported wire type {w}")),
        };
        Ok(Some((field, v)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(sym: &str) -> Vec<(String, char)> {
        descriptors(sym).into_iter().map(|d| (d.name, d.kind)).collect()
    }

    #[test]
    fn descriptors_of_methods_and_impls() {
        assert_eq!(
            names("rust-analyzer cargo std 1.0.0 process/Command#status()."),
            vec![("process".into(), '/'), ("Command".into(), '#'), ("status".into(), '(')]
        );
        assert_eq!(
            names("rust-analyzer cargo just 1.0.0 config/impl#[Config][Display]fmt()."),
            vec![("config".into(), '/'), ("Config".into(), '#'), ("fmt".into(), '(')]
        );
        assert_eq!(
            names("rust-analyzer cargo just 1.0.0 error/impl#[`Error<'_>`]from()."),
            vec![("error".into(), '/'), ("Error".into(), '#'), ("from".into(), '(')]
        );
        assert_eq!(names("rust-analyzer cargo std 1.0.0 fs/write()."), vec![("fs".into(), '/'), ("write".into(), '(')]);
        assert_eq!(names("rust-analyzer cargo x 1 m/`r#type`#[T]new()."), vec![("m".into(), '/'), ("r#type".into(), '#'), ("new".into(), '(')]);
    }

    fn varint(mut v: u64, out: &mut Vec<u8>) {
        loop {
            let b = (v & 0x7f) as u8;
            v >>= 7;
            if v == 0 {
                out.push(b);
                return;
            }
            out.push(b | 0x80);
        }
    }

    fn field(n: u32, payload: &[u8], out: &mut Vec<u8>) {
        varint(((n as u64) << 3) | 2, out);
        varint(payload.len() as u64, out);
        out.extend_from_slice(payload);
    }

    #[test]
    fn decodes_documents_and_resolves_positions() {
        let sym = "rust-analyzer cargo demo 0.1.0 a/Foo#bar().";
        let occurrence = |line: u64, col: u64, role: u64| {
            let mut o = vec![];
            let mut range = vec![];
            for v in [line, col, col + 3] {
                varint(v, &mut range);
            }
            field(1, &range, &mut o);
            field(2, sym.as_bytes(), &mut o);
            varint(3 << 3, &mut o);
            varint(role, &mut o);
            o
        };
        let mut doc = vec![];
        field(1, b"src/a.rs", &mut doc);
        field(2, &occurrence(4, 11, 1), &mut doc);
        field(2, &occurrence(9, 8, 0), &mut doc);
        let mut index = vec![];
        field(2, &doc, &mut index);
        let ix = Index::decode(&index).unwrap();
        assert_eq!(ix.file_index("src/a.rs"), Some(0));
        let s = ix.at(0, 10, 8, "bar").unwrap();
        assert_eq!(ix.defs(s), &[(0, 5)]);
        assert_eq!(ix.at(0, 10, 2, "bar"), Some(s), "falls back to the name on the line");
        assert_eq!(ix.at(0, 10, 2, "baz"), None);
        assert_eq!(ix.path(s).as_deref(), Some("demo::a::Foo::bar"));
        assert_eq!(ix.owner(s).as_deref(), Some("Foo"));

        // Two lines inserted at the top of the file since it was indexed: line 12 is old line 10.
        let mut ix = ix;
        ix.set_line_map(&BTreeMap::from([("src/a.rs".to_string(), vec![(0, 0, 1, 2)])]));
        assert_eq!(ix.at(0, 12, 8, "bar"), Some(s));
        assert_eq!(ix.at(0, 1, 8, "bar"), None, "an inserted line is not in the index");
        assert!(ix.defined_at(s, 0, 7));
    }

    #[test]
    fn line_maps_follow_insertions_deletions_and_changes() {
        let mut ix = Index::default();
        ix.files.push("src/a.rs".into());
        // old 3 -> new 3..4 (changed), old 7..8 deleted after new 7 (old 6), new 10..11 inserted
        // after old 10 (new 9)
        ix.set_line_map(&BTreeMap::from([("src/a.rs".to_string(), vec![(3, 1, 3, 2), (7, 2, 7, 0), (10, 0, 10, 2)])]));
        let r = |l| ix.remap(0, l);
        assert_eq!((r(2), r(3), r(4), r(5)), (Some(2), None, None, Some(4)));
        assert_eq!((r(7), r(8)), (Some(6), Some(9)), "new 7 is old 6; new 8 is old 9 after the deletion");
        assert_eq!((r(9), r(10), r(11), r(12)), (Some(10), None, None, Some(11)));
        assert_eq!(ix.remap(1, 5), Some(5), "files without hunks are unchanged");
    }
}
