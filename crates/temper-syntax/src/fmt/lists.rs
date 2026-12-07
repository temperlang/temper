//! Lists' and blocks' layouts: which gaps in a list or block break
//! the line.

use super::comments::starts_comment;
use super::facts::{arm_list, nodes};
use super::formatter::Formatter;
use crate::lex::TokenKind;
use crate::operator::Operator;
use crate::parse::Parsed;
use crate::tree::{NodeId, NodeKind};
use std::collections::{HashMap, HashSet};

/// A bracketed list: arguments, parameters, a list or object literal, or
/// type arguments, of two or more items or with a trailing comma; or a
/// single item in `( )`, `[ ]` or `< >` (in `{ }`, it may be a block's
/// statement); quasi-quotes' `\( )` and `\{ }` as `( )` and `{ }`; and
/// a `when` body's arms, whose commas are those that end an arm. Its
/// fields are indices in [`Formatter`]'s tokens.
#[derive(Debug)]
pub(super) struct List {
    open: usize,
    close: usize,
    commas: Vec<usize>,
    /// Whether a comma ends it, which puts one item per line, or keeps
    /// items written over several lines as written.
    trailing_comma: bool,
    /// Whether it's a `when` body's arms, which never hug and go one per
    /// line when written over lines.
    arms: bool,
}

/// Where a list may break: the gap after its open bracket, before or
/// after one of its commas, or before its close bracket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Place {
    AfterOpen,
    BeforeComma,
    AfterComma,
    BeforeClose,
}

/// How a list is laid out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Layout {
    /// Its line breaks as written: it has comments between items, an
    /// item that must end its line, is in a string, or has a trailing
    /// comma and items written over several lines.
    Kept,
    /// On one line: no line break after its open bracket.
    Flat,
    /// Its items together on one line between the brackets' lines: a line
    /// break after its open bracket, and no trailing comma.
    Hug,
    /// One item per line: a trailing comma, with the items written on
    /// one line.
    Tall,
}

impl Layout {
    /// Whether the list breaks the line at a place, given whether it's
    /// broken there as written.
    fn breaks(self, place: Place, written: bool) -> bool {
        match self {
            Layout::Kept => written,
            Layout::Flat => false,
            Layout::Hug => matches!(place, Place::AfterOpen | Place::BeforeClose),
            Layout::Tall => place != Place::BeforeComma,
        }
    }
}

/// The source's lists, given each token's index by its start, and the
/// `,`s that join a `when` arm's alternatives, which aren't the list's.
fn find_lists(
    parsed: &Parsed,
    index: &HashMap<u32, usize>,
    alternatives: &HashSet<u32>,
) -> Vec<List> {
    use Operator::*;
    let tree = parsed.tree();
    let mut lists = Vec::new();
    for id in nodes(parsed) {
        let children = tree.children(id);
        let arms = arm_list(parsed, id).is_some();
        let NodeKind::Op(
            Paren | ParenGroup | EscParen | Square | SquareGroup | CurlyGroup | EscCurly | Angle,
        ) = tree.kind(id)
        else {
            if !arms {
                continue;
            }
            // A `when` body: the `{ }` after its header.
            let open = children
                .iter()
                .position(|&c| parsed.token(c).is_some_and(|t| parsed.token_text(t) == "{"));
            if let Some(list) =
                open.and_then(|o| find_list(parsed, index, alternatives, &children[o..]))
            {
                lists.push(List { arms, ..list });
            }
            continue;
        };
        for w in children.windows(3) {
            lists.extend(find_list(parsed, index, alternatives, w));
        }
    }
    lists
}

/// The list that `w`, an open bracket, an item or a comma list, and a
/// close bracket, makes, if it's one.
fn find_list(
    parsed: &Parsed,
    index: &HashMap<u32, usize>,
    alternatives: &HashSet<u32>,
    w: &[NodeId],
) -> Option<List> {
    use Operator::*;
    let tree = parsed.tree();
    let (open, close) = (parsed.token(*w.first()?)?, parsed.token(*w.get(2)?)?);
    let brackets = (parsed.token_text(open), parsed.token_text(close));
    let list = match tree.kind(w[1]) {
        NodeKind::Op(Comma) => matches!(
            brackets,
            ("(" | "\\(", ")") | ("[", "]") | ("{" | "\\{", "}") | ("<", ">")
        ),
        NodeKind::Token => false,
        _ => matches!(brackets, ("(" | "\\(", ")") | ("[", "]") | ("<", ">")),
    };
    if !list || open.synthetic || close.synthetic {
        return None;
    }
    let (&open, &close) = (index.get(&open.start)?, index.get(&close.start)?);
    let single = tree.kind(w[1]) != NodeKind::Op(Comma);
    let items = if single { &[][..] } else { tree.children(w[1]) };
    let commas: Vec<usize> = (items.iter())
        .filter_map(|&c| parsed.token(c))
        .filter(|t| !t.synthetic && parsed.token_text(*t) == ",")
        .filter(|t| !alternatives.contains(&t.start))
        .filter_map(|t| index.get(&t.start).copied())
        .collect();
    Some(List {
        open,
        close,
        trailing_comma: commas.last() == Some(&(close - 1)),
        commas,
        arms: false,
    })
}

impl Formatter<'_> {
    /// Finds the lists and decides their layouts, inner lists first, so
    /// an outer list sees its items' line breaks as formatted; then the
    /// blocks' line breaks ([`Self::block_breaks`]).
    pub(super) fn plan(&mut self, parsed: &Parsed, in_string: &[bool]) {
        let n = self.tokens.len();
        let index: HashMap<u32, usize> = (self.tokens.iter().enumerate())
            .map(|(i, t)| (t.start, i))
            .collect();
        self.lists = find_lists(parsed, &index, &self.alternatives);
        self.places = vec![None; n + 1];
        for (id, list) in self.lists.iter().enumerate() {
            // Before a comma first: an empty item's gap, also after the
            // open bracket or a comma, is that place.
            for &comma in &list.commas {
                self.places[comma] = Some((id, Place::BeforeComma));
            }
            self.places[list.open + 1] = Some((id, Place::AfterOpen));
            for &comma in &list.commas {
                if comma + 1 < list.close {
                    self.places[comma + 1] = Some((id, Place::AfterComma));
                }
            }
            self.places[list.close] = Some((id, Place::BeforeClose));
        }
        // For the gap before each token: whether it has a line break as
        // written; whether the output has one there that isn't a list's to
        // change, or an inner list's; and whether prose comes before it.
        let mut newlines = vec![false; n + 1];
        let mut breaks = vec![false; n + 1];
        let mut prose = vec![false; n + 1];
        for j in 1..n {
            let (p, t) = (self.tokens[j - 1], self.tokens[j]);
            let gap = &self.source[p.end as usize..t.start as usize];
            newlines[j] = gap.contains('\n');
            prose[j] = self.range_of(t.start).is_none_or(|r| r.start > p.start);
            let ours = self.places[j].is_some() && self.code_gaps[j];
            breaks[j] = newlines[j] && !ours;
        }
        // An item may span lines, its own interior following its own
        // rules, unless a comment comes before or after it, or its last
        // token must end its line (a multi-quoted string's): then what
        // follows can't join its last line. Nor may one starting with `<`
        // move, as space before `<` decides whether it's a bracket.
        let item_fits = |first: usize, end: usize| {
            let Some(last) = end.checked_sub(1).filter(|&last| first <= last) else {
                return true;
            };
            let (a, z) = (self.tokens[first], self.tokens[last]);
            a.kind != TokenKind::Comment
                && &self.source[a.range()] != "<"
                && z.kind != TokenKind::Comment
                && !(in_string[last] && z.kind != TokenKind::RightDelimiter)
        };
        // How many gaps before each token have prose before them, and how
        // many tokens before it are kept, so each list asks in one step.
        let count = |flags: &[bool]| -> Vec<usize> {
            let mut sums = vec![0; flags.len() + 1];
            for (i, &f) in flags.iter().enumerate() {
                sums[i + 1] = sums[i] + usize::from(f);
            }
            sums
        };
        let (prose_before, kept_before) = (count(&prose), count(&self.kept));
        let mut order: Vec<usize> = (0..self.lists.len()).collect();
        order.sort_by_key(|&i| self.lists[i].close - self.lists[i].open);
        self.layouts = vec![Layout::Kept; self.lists.len()];
        for id in order {
            let list = &self.lists[id];
            // Each item runs from after the open bracket or a comma to the
            // next comma or the close bracket; the line breaks between
            // them are the list's.
            let ends = list.commas.iter().copied().chain([list.close]);
            let starts = [list.open].into_iter().chain(list.commas.iter().copied());
            let kept = prose_before[list.close + 1] > prose_before[list.open + 1]
                || kept_before[list.close + 1] > kept_before[list.open]
                || starts.zip(ends).any(|(start, end)| {
                    breaks[start + 1] || breaks[end] || !item_fits(start + 1, end)
                });
            // With a trailing comma, items written over several lines (a
            // line break around a comma between them) stay as written.
            let between = list.commas.split_last().map_or(&[][..], |(_, c)| c);
            let spread = || between.iter().any(|&c| newlines[c] || newlines[c + 1]);
            let layout = if kept {
                Layout::Kept
            } else if list.arms && (list.trailing_comma || newlines[list.open + 1] || spread()) {
                // Arms written over lines go one per line, never hugging.
                Layout::Tall
            } else if list.trailing_comma && spread() {
                Layout::Kept
            } else if list.trailing_comma {
                Layout::Tall
            } else if newlines[list.open + 1] {
                Layout::Hug
            } else {
                Layout::Flat
            };
            self.layouts[id] = layout;
            // Its line breaks, for the lists around it.
            let places = [list.open + 1, list.close].into_iter();
            for j in places.chain(list.commas.iter().map(|c| c + 1)) {
                if let Some((_, place)) = self.places[j] {
                    breaks[j] |= layout.breaks(place, newlines[j]);
                }
            }
        }
        self.splits = self.block_breaks(parsed, &index, &breaks, in_string);
    }

    /// For the gap before each token, whether the block rule breaks the
    /// line there: a block (`{ }` holding statements, and a function
    /// literal's body after its `=>` header) over several lines puts each
    /// statement on a line of its own, breaking after a `;` with the next
    /// statement on its line, and its contents on lines of their own,
    /// breaking after the `{` (or `=>`) and before the `}`; but its only
    /// statement, if it starts on the `{` line and ends on the `}` line,
    /// hugs its braces. A file's or code block's top level over several
    /// lines puts each statement on a line of its own too. Lines are as
    /// formatted: `breaks` for the gaps, a multi-line token counting too.
    /// These breaks never make a block span lines, or change whether a
    /// statement hugs, so formatting again breaks the same gaps.
    fn block_breaks(
        &self,
        parsed: &Parsed,
        index: &HashMap<u32, usize>,
        breaks: &[bool],
        in_string: &[bool],
    ) -> Vec<bool> {
        use Operator::*;
        let (n, tree) = (self.tokens.len(), parsed.tree());
        // How many line breaks come before each token, from the first.
        let mut lines = vec![0; n + 1];
        for j in 1..=n {
            let multi_line = self.text(self.tokens[j - 1]).contains('\n');
            lines[j] = lines[j - 1] + usize::from(breaks[j] || multi_line);
        }
        let at = |id: NodeId| {
            let token = parsed.token(id).filter(|t| !t.synthetic)?;
            Some((index.get(&token.start).copied()?, parsed.token_text(token)))
        };
        // How many statements the items hold (each a statement, or a `;`
        // list of them), and the gaps after `;`s with the next statement
        // on their line.
        let statements = |items: &[NodeId]| {
            let (mut count, mut gaps, mut semi) = (0, Vec::new(), None);
            for &item in items {
                let parts = match tree.kind(item) {
                    NodeKind::Op(Semi) => tree.children(item),
                    _ => std::slice::from_ref(&item),
                };
                for &part in parts {
                    if tree.kind(part) != NodeKind::Token {
                        count += 1;
                        gaps.extend(
                            semi.take()
                                .filter(|&s: &usize| lines[self.next_code[s + 1]] == lines[s])
                                .map(|s| s + 1),
                        );
                    } else if let Some((s, ";")) = at(part) {
                        semi = Some(s);
                    }
                }
            }
            (count, gaps)
        };
        let mut splits = vec![false; n + 1];
        for id in nodes(parsed) {
            let kind = tree.kind(id);
            let children = tree.children(id);
            if !matches!(kind, NodeKind::Op(Curly | CurlyGroup | EscCurly)) {
                continue;
            }
            let opens = |&c: &NodeId| matches!(at(c), Some((_, "{" | "\\{")));
            let Some(o) = children.iter().position(opens) else {
                continue;
            };
            let (Some((open, _)), Some((close, "}"))) =
                (at(children[o]), children.last().and_then(|&c| at(c)))
            else {
                continue;
            };
            let items = &children[o + 1..children.len() - 1];
            // An object literal's items are a list's.
            let object = kind != NodeKind::Op(Curly)
                && matches!(items, [c] if matches!(tree.kind(*c), NodeKind::Op(Comma | LowColon)));
            // So are a `when` body's arms.
            let arms = arm_list(parsed, id).is_some();
            if object || arms || in_string[open] || lines[close] == lines[open] {
                continue;
            }
            // A function literal's statements follow its header's `=>`.
            let (mut header, mut body) = (open, items.to_vec());
            let head = (items.first()).filter(|&&c| matches!(tree.kind(c), NodeKind::Op(Arrow)));
            if let Some(&head) = head {
                let parts = tree.children(head);
                let ends = |&c: &NodeId| matches!(at(c), Some((_, "=>")));
                if let Some(a) = parts.iter().position(ends) {
                    header = at(parts[a]).map_or(open, |(i, _)| i);
                    body = parts[a + 1..].iter().chain(&items[1..]).copied().collect();
                }
            }
            let (count, gaps) = statements(&body);
            // Its only statement hugs if it starts on the `{` line, after
            // the header if any, and ends on the `}` line.
            let first = self.next_code[header + 1];
            let hug = count == 1 && lines[first] == lines[open] && lines[close] == lines[close - 1];
            if hug {
                continue;
            }
            splits[header + 1] |= first < close && lines[first] == lines[header];
            // Unless a `// fmt: off` region ends at the `}`.
            splits[close] |= lines[close] == lines[close - 1] && !self.kept[close - 1];
            for gap in gaps {
                splits[gap] = true;
            }
        }
        // The top level, in each code block over several lines.
        let root = parsed.root();
        let items = match tree.kind(root) {
            NodeKind::Op(Root) => tree.children(root),
            _ => std::slice::from_ref(&root),
        };
        let range = |i: usize| self.range_of(self.tokens[i].start).map(|r| r.start);
        let mut extents: HashMap<Option<u32>, (usize, usize)> = HashMap::new();
        for i in 0..n {
            extents.entry(range(i)).or_insert((i, i)).1 = i;
        }
        for gap in statements(items).1 {
            let (first, last) = extents[&range(gap)];
            splits[gap] |= lines[last] > lines[first];
        }
        // But not after prose (in markdown, a list item's marker too), nor
        // before a token that stays put.
        for (split, pair) in splits[1..].iter_mut().zip(self.tokens.windows(2)) {
            let prose = pair[0].kind == TokenKind::Comment && !starts_comment(self.text(pair[0]));
            *split = *split && !prose && !self.stays_put(pair[1]);
        }
        splits
    }

    /// Whether a block or a list's layout breaks the gap before the
    /// current token, or a list's joins it, or leaves it as written
    /// (`None`).
    pub(super) fn wanted_break(&self) -> Option<bool> {
        if self.splits[self.index] {
            return Some(true);
        }
        let (id, place) = self.places.get(self.index).copied().flatten()?;
        match self.layouts[id] {
            Layout::Kept => None,
            layout => Some(layout.breaks(place, false)),
        }
    }
}
