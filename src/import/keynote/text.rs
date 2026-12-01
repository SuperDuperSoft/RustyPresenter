//! Keynote's text (`TSWP.StorageArchive`): one string for a whole box, plus tables of character positions where a
//! paragraph style, list style, list level or character style starts. Positions count UTF-16 units, as on the Mac,
//! so the text is held as UTF-16 here and an untrusted position can never cut a character in half: positions past
//! the end are dropped, and one inside a surrogate pair moves to the next character.
use super::model::{Para, Run};
use super::read::{ty, Doc};
use super::style::Caps;
use std::cell::RefCell;
use std::collections::HashMap;

/// The most UTF-16 units read from one box (Keynote boxes hold a few hundred; the app keeps 500 paragraphs anyway).
const MAX_UNITS: usize = 200_000;
/// The most paragraphs, and runs in one paragraph, kept from one box.
const MAX_PARAS: usize = 1_000;
const MAX_RUNS: usize = 500;
/// The most entries read from one attribute table.
const MAX_ENTRIES: usize = 100_000;
/// The deepest list level the app has.
const MAX_LEVEL: u64 = 8;
/// What a run and a paragraph kept cost against the document's work budget (each byte of text costs 1): enough that
/// a box of many tiny runs, read again for every slide that shows it, cannot fill the memory.
const RUN_COST: u64 = 64;
const PARA_COST: u64 = 128;
/// What reading a box or a list style costs, before its bytes.
const READ_COST: u64 = 64;

const NEWLINE: u16 = 0x0A;
const PARA_SEP: u16 = 0x2029;
const LINE_SEP: u16 = 0x2028;
const VTAB: u16 = 0x0B;
const TAB: u16 = 0x09;
const OBJECT: u16 = 0xFFFC;

/// A table of `(position, value)`, sorted by position.
type Table = Vec<(usize, Option<u64>)>;

/// Boxes and list styles already read. A master's boxes show on every slide, and a crafted file can point a
/// thousand objects at one box, so each box is read once (once per slide number when it holds a slide-number
/// field); every use is still charged for what it keeps.
#[derive(Default)]
pub(super) struct Cache {
    /// `(storage, number or 0)` to its paragraphs.
    paras: RefCell<HashMap<(u64, usize), Vec<Para>>>,
    /// Whether a storage holds a slide-number field.
    numbered: RefCell<HashMap<u64, bool>>,
    lists: RefCell<HashMap<u64, Option<ListStyle>>>,
}

/// The text of a box as paragraphs with resolved looks. A slide-number field shows `number`. Nothing once the
/// document's work budget is spent.
pub(super) fn paragraphs(doc: &Doc, storage: Option<u64>, number: usize) -> Vec<Para> {
    let Some(id) = storage else { return Vec::new() };
    let numbered = doc.text.numbered.borrow().get(&id).copied();
    if let Some(numbered) = numbered {
        if let Some(paras) = doc.text.paras.borrow().get(&(id, if numbered { number } else { 0 })) {
            return if doc.charge(kept_cost(paras)) { paras.clone() } else { Vec::new() };
        }
    }
    let Some(st) = Storage::read(doc, storage) else { return Vec::new() };
    let numbered = st.numbered(doc);
    let paras = build(doc, &st, number);
    if !doc.charge(kept_cost(&paras)) {
        return Vec::new();
    }
    doc.text.numbered.borrow_mut().insert(id, numbered);
    doc.text.paras.borrow_mut().insert((id, if numbered { number } else { 0 }), paras.clone());
    paras
}

/// What keeping `paras` costs against the work budget.
fn kept_cost(paras: &[Para]) -> u64 {
    paras.iter().map(|p| PARA_COST + p.runs.iter().map(|r| RUN_COST + r.text.len() as u64).sum::<u64>()).sum()
}

fn build(doc: &Doc, st: &Storage, number: usize) -> Vec<Para> {
    let mut lists = Lists::default();
    let mut out = Vec::new();
    for (start, end) in st.para_ranges() {
        let para_style = at(&st.para_styles, start);
        let look = doc.para_look(para_style);
        let level = at(&st.levels, start).unwrap_or(0).min(MAX_LEVEL) as u8;
        let bullet = lists.label(doc, at(&st.list_styles, start), level);
        let mut runs = Vec::new();
        for (x, y) in st.run_ranges(start, end) {
            let char_style = at(&st.char_styles, x);
            let (style, caps) = doc.char_look(char_style, para_style);
            let text = with_caps(st.text(doc, x, y, number), caps);
            push_run(&mut runs, Run { text, style });
        }
        if runs.is_empty() {
            let (style, _) = doc.char_look(None, para_style);
            runs.push(Run { text: String::new(), style });
        }
        out.push(Para {
            runs,
            align: look.align,
            level,
            bullet,
            line: look.line,
            before: look.before,
            after: look.after,
            indent: look.indent,
            first_indent: look.first_indent,
            right_indent: look.right_indent,
        });
    }
    out
}

/// The text of a box as plain text (presenter notes): paragraphs on their own lines, fields left out.
pub(super) fn plain(doc: &Doc, storage: Option<u64>) -> String {
    let Some(st) = Storage::read(doc, storage) else { return String::new() };
    let lines: Vec<String> = st.para_ranges().into_iter().map(|(s, e)| st.text(doc, s, e, 0)).collect();
    lines.join("\n").trim_end().to_string()
}

/// True when the words would show nothing (Keynote does not draw an empty box's text).
pub(super) fn is_blank(paras: &[Para]) -> bool {
    paras.iter().flat_map(|p| &p.runs).all(|r| r.text.trim().is_empty())
}

/// Adds a run, joining it to the one before when the look is the same.
fn push_run(runs: &mut Vec<Run>, run: Run) {
    match runs.last_mut() {
        Some(last) if last.style == run.style => last.text.push_str(&run.text),
        _ => runs.push(run),
    }
}

struct Storage {
    units: Vec<u16>,
    para_styles: Table,
    list_styles: Table,
    char_styles: Table,
    attachments: Table,
    levels: Table,
}

impl Storage {
    /// `TSWP.StorageArchive`: 3 text (repeated, joined), 5 paragraph styles, 6 list levels, 7 list styles,
    /// 8 character styles, 9 attachments.
    fn read(doc: &Doc, id: Option<u64>) -> Option<Storage> {
        let m = doc.objs.get_kind(id?, &[ty::STORAGE, ty::STORAGE_2])?.msg;
        if !doc.charge(READ_COST + Doc::bytes_cost(m.0.len())) {
            return None;
        }
        let mut units = Vec::new();
        for s in m.strings(3) {
            units.extend(s.encode_utf16().take(MAX_UNITS - units.len()));
            if units.len() >= MAX_UNITS {
                break;
            }
        }
        let len = units.len();
        let tab = |n: u32, inherit: bool| m.msg(n).map(|t| table(&units, t, inherit)).unwrap_or_default();
        Some(Storage {
            para_styles: tab(5, true),
            list_styles: tab(7, true),
            char_styles: tab(8, false),
            attachments: tab(9, false),
            levels: m.msg(6).map(|t| levels(t, len)).unwrap_or_default(),
            units,
        })
    }

    /// Each paragraph's `[start, end)` without its separator, at most `MAX_PARAS`.
    fn para_ranges(&self) -> Vec<(usize, usize)> {
        let mut out = Vec::new();
        let mut start = 0;
        for (i, &u) in self.units.iter().enumerate() {
            if out.len() + 1 >= MAX_PARAS {
                break;
            }
            if u == NEWLINE || u == PARA_SEP {
                out.push((start, i));
                start = i + 1;
            }
        }
        out.push((start, self.units.len()));
        out
    }

    /// True when the text holds a slide-number field, so it reads differently on each slide.
    fn numbered(&self, doc: &Doc) -> bool {
        self.attachments.iter().filter_map(|(_, id)| *id).any(|id| doc.objs.get(id).is_some_and(|o| o.kind == ty::NUMBER_ATTACHMENT))
    }

    /// A paragraph split where its character style changes, at most `MAX_RUNS` pieces. The table is sorted, so only
    /// the entries inside the paragraph are looked at (a scan of the whole table for each of a thousand paragraphs
    /// would cost a hundred million steps for one box).
    fn run_ranges(&self, start: usize, end: usize) -> Vec<(usize, usize)> {
        let first = self.char_styles.partition_point(|(i, _)| *i <= start);
        let mut cuts: Vec<usize> = self.char_styles[first..].iter().map(|(i, _)| *i).take_while(|i| *i < end).take(MAX_RUNS - 1).collect();
        cuts.dedup();
        let mut out = Vec::new();
        let mut from = start;
        for c in cuts.into_iter().chain([end]) {
            if c > from {
                out.push((from, c));
                from = c;
            }
        }
        out
    }

    /// The text in `[x, y)`: line breaks become `\n`, a slide-number field becomes `number`, other fields and
    /// control characters (but tabs) are left out.
    fn text(&self, doc: &Doc, x: usize, y: usize, number: usize) -> String {
        let mut buf: Vec<u16> = Vec::with_capacity(y - x);
        for i in x..y {
            match self.units[i] {
                LINE_SEP | VTAB | NEWLINE => buf.push(NEWLINE),
                OBJECT => {
                    let k = self.attachments.partition_point(|(at, _)| *at < i);
                    let field = self.attachments.get(k).filter(|(at, _)| *at == i).and_then(|(_, id)| *id);
                    if number > 0 && field.and_then(|id| doc.objs.get(id)).is_some_and(|o| o.kind == ty::NUMBER_ATTACHMENT) {
                        buf.extend(number.to_string().encode_utf16());
                    }
                }
                u if u < 0x20 && u != TAB => {}
                u => buf.push(u),
            }
        }
        String::from_utf16_lossy(&buf)
    }
}

/// An `ObjectAttributeTable` (`1 entries {1 position, 2 object}`), sorted, positions moved onto character
/// boundaries and past-the-end ones dropped. With `inherit`, an entry without an object keeps the one before.
fn table(units: &[u16], t: super::proto::Msg, inherit: bool) -> Table {
    let mut entries: Vec<(usize, Option<u64>)> = t
        .msgs(1)
        .take(MAX_ENTRIES)
        .filter_map(|e| Some((boundary(units, e.u32(1)? as usize)?, e.reference(2))))
        .collect();
    entries.sort_by_key(|(i, _)| *i);
    if inherit {
        let mut prev = None;
        for e in &mut entries {
            e.1 = e.1.or(prev);
            prev = e.1;
        }
    }
    entries
}

/// A `ParaDataAttributeTable` (`1 entries {1 position, 2 first}`): the list level of each paragraph.
fn levels(t: super::proto::Msg, len: usize) -> Table {
    let mut entries: Table = t
        .msgs(1)
        .take(MAX_ENTRIES)
        .filter_map(|e| Some((e.u32(1)? as usize, Some(e.u64(2).unwrap_or(0)))))
        .filter(|(i, _)| *i <= len)
        .collect();
    entries.sort_by_key(|(i, _)| *i);
    entries
}

/// `i` when it is a character boundary of the text, the next one when it is inside a surrogate pair, `None` past
/// the end.
fn boundary(units: &[u16], i: usize) -> Option<usize> {
    if i > units.len() {
        return None;
    }
    let inside = i > 0 && i < units.len() && (0xDC00..0xE000).contains(&units[i]) && (0xD800..0xDC00).contains(&units[i - 1]);
    Some(if inside { i + 1 } else { i })
}

/// The value of the last entry at or before `i`.
fn at(table: &Table, i: usize) -> Option<u64> {
    let n = table.partition_point(|(at, _)| *at <= i);
    n.checked_sub(1).and_then(|k| table[k].1)
}

fn with_caps(text: String, caps: Caps) -> String {
    match caps {
        Caps::All => text.to_uppercase(),
        Caps::Title => {
            let mut out = String::with_capacity(text.len());
            let mut start = true;
            for c in text.chars() {
                if start { out.extend(c.to_uppercase()) } else { out.push(c) }
                start = c.is_whitespace();
            }
            out
        }
        // Small capitals have no plain-text form; the words stay as typed.
        Caps::None | Caps::Small => text,
    }
}

/// Numbers lists: a count per level of the list style in use, restarted when the list style changes.
#[derive(Default)]
struct Lists {
    style: Option<u64>,
    counts: [u32; MAX_LEVEL as usize + 1],
}

/// `TSWP.ListStyleArchive`, as far as it is used: 11 the label kind per level, 15 the number style per level, 16 the
/// bullet text per level. Read once per style (each read walks the whole message), keeping only the levels the app
/// has.
#[derive(Clone)]
struct ListStyle {
    kinds: Vec<u64>,
    numbers: Vec<u64>,
    strings: Vec<String>,
}

impl ListStyle {
    fn of(doc: &Doc, id: u64) -> Option<ListStyle> {
        if let Some(s) = doc.text.lists.borrow().get(&id) {
            return s.clone();
        }
        let levels = MAX_LEVEL as usize + 1;
        let first = |mut v: Vec<u64>| {
            v.truncate(levels);
            v
        };
        let style = doc.objs.get_kind(id, &[ty::LIST_STYLE]).filter(|o| doc.charge(READ_COST + Doc::bytes_cost(o.msg.0.len()))).map(|o| ListStyle {
            kinds: first(o.msg.packed(11)),
            numbers: first(o.msg.packed(15)),
            strings: o.msg.strings(16).take(levels).map(|s| s.chars().take(8).collect()).collect(),
        });
        doc.text.lists.borrow_mut().insert(id, style.clone());
        style
    }
}

impl Lists {
    /// The bullet or number for a paragraph with list style `style` at `level`; `None` when it is not a list item.
    fn label(&mut self, doc: &Doc, style: Option<u64>, level: u8) -> Option<String> {
        if style != self.style {
            self.style = style;
            self.counts = Default::default();
        }
        let m = ListStyle::of(doc, style?)?;
        let level = usize::from(level);
        let pick = |v: &[u64]| v.get(level.min(v.len().saturating_sub(1))).copied();
        let kind = pick(&m.kinds);
        if kind.is_none_or(|k| k == 0) {
            return None;
        }
        self.counts[level] = self.counts[level].saturating_add(1).min(100_000);
        for c in &mut self.counts[level + 1..] {
            *c = 0;
        }
        match kind {
            Some(3) => Some(number_label(self.counts[level], pick(&m.numbers).unwrap_or(0))),
            Some(2) => {
                let strings = &m.strings;
                let s = strings.get(level.min(strings.len().saturating_sub(1))).cloned().filter(|s| !s.trim().is_empty());
                Some(s.unwrap_or_else(|| "•".to_string()))
            }
            // A picture bullet is not read; a plain bullet stands in.
            _ => Some("•".to_string()),
        }
    }
}

/// `n` in list number style `kind`: 0-2 decimal, 3-5 upper roman, 6-8 lower roman, 9-11 upper letters, 12-14 lower
/// letters; within each three, "1.", "(1)" and "1)".
fn number_label(n: u32, kind: u64) -> String {
    let kind = if kind < 15 { kind } else { 0 };
    let label = match kind / 3 {
        1 => roman(n),
        2 => roman(n).to_lowercase(),
        3 => letters(n),
        4 => letters(n).to_lowercase(),
        _ => n.to_string(),
    };
    match kind % 3 {
        1 => format!("({label})"),
        2 => format!("{label})"),
        _ => format!("{label}."),
    }
}

/// A, B, ... Z, AA, AB, ...
fn letters(mut n: u32) -> String {
    let mut out = Vec::new();
    while n > 0 {
        n -= 1;
        out.push(b'A' + (n % 26) as u8);
        n /= 26;
    }
    out.reverse();
    String::from_utf8(out).unwrap_or_default()
}

/// Roman numerals up to 3999; past that, plain digits.
fn roman(mut n: u32) -> String {
    if n == 0 || n > 3999 {
        return n.to_string();
    }
    let mut out = String::new();
    for (v, r) in [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] {
        while n >= v {
            out.push_str(r);
            n -= v;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_numbers_go_past_z() {
        assert_eq!(letters(1), "A");
        assert_eq!(letters(26), "Z");
        assert_eq!(letters(27), "AA");
        assert_eq!(letters(53), "BA");
        assert_eq!(number_label(3, 0), "3.");
        assert_eq!(number_label(4, 4), "(IV)");
        assert_eq!(number_label(2, 8), "ii)");
        assert_eq!(number_label(28, 12), "ab.");
        assert_eq!(number_label(5, 99), "5.");
        assert_eq!(roman(1994), "MCMXCIV");
        assert_eq!(roman(5000), "5000");
    }

    #[test]
    fn positions_never_cut_a_character() {
        // "a😀b": the emoji is two UTF-16 units (1 and 2).
        let units: Vec<u16> = "a😀b".encode_utf16().collect();
        assert_eq!(boundary(&units, 0), Some(0));
        assert_eq!(boundary(&units, 1), Some(1));
        assert_eq!(boundary(&units, 2), Some(3), "inside the pair moves past it");
        assert_eq!(boundary(&units, 4), Some(4));
        assert_eq!(boundary(&units, 5), None);
    }

    #[test]
    fn table_lookup_takes_the_last_entry_at_or_before() {
        let t: Table = vec![(0, Some(1)), (5, Some(2)), (9, None)];
        assert_eq!(at(&t, 0), Some(1));
        assert_eq!(at(&t, 4), Some(1));
        assert_eq!(at(&t, 5), Some(2));
        assert_eq!(at(&t, 20), None);
        assert_eq!(at(&Vec::new(), 3), None);
    }

    #[test]
    fn capitals_apply_to_the_text() {
        assert_eq!(with_caps("good news".into(), Caps::All), "GOOD NEWS");
        assert_eq!(with_caps("good news".into(), Caps::Title), "Good News");
        assert_eq!(with_caps("as typed".into(), Caps::Small), "as typed");
    }
}
