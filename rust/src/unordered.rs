//! Position-to-slot matching shared by the Tantivy scorer and snippet renderer.
//! An edge is (token position, query slot). Synonyms can emit several edges
//! at one position, but that position can start only one augmenting path.

#[derive(Default)]
pub(crate) struct Window {
    pub edges: Vec<(u32, usize)>,
    // Each occupied slot points to the first edge of its assigned position.
    assigned: Vec<usize>,
    parent: Vec<usize>,
    queue: Vec<usize>,
}

const FREE: usize = usize::MAX;

impl Window {
    /// Find a complete assignment on sorted edges. Never allocate
    /// by distance or position (either may be close to u32::MAX).
    pub fn find(&mut self, gaps: &[u32], minimum: u32) -> bool {
        let slots = gaps.len() + 1;
        let span = gaps
            .iter()
            .fold(0u32, |n, gap| n.saturating_add(*gap).saturating_add(1));
        self.assigned.resize(slots, FREE);
        self.parent.resize(slots, FREE);
        let mut start = self.edges.partition_point(|&(p, _)| p < minimum);
        while start < self.edges.len() {
            let end = self.edges[start].0.saturating_add(span);
            self.assigned.fill(FREE);
            let mut filled = 0;
            let mut i = start;
            while i < self.edges.len() && self.edges[i].0 <= end {
                if self.augment(i) {
                    filled += 1;
                    if filled == slots {
                        return true;
                    }
                }
                i = self.next(i);
            }
            if i == self.edges.len() {
                break;
            }
            start = self.next(start);
        }
        false
    }

    fn next(&self, i: usize) -> usize {
        let p = self.edges[i].0;
        let mut j = i + 1;
        while j < self.edges.len() && self.edges[j].0 == p {
            j += 1;
        }
        j
    }

    // Breadth-first reassignment avoids both factorial permutations and a
    // recursion depth controlled by the user's query.
    fn augment(&mut self, new: usize) -> bool {
        self.parent.fill(FREE);
        self.queue.clear();
        let root = self.assigned.len();
        self.queue.push(root);
        let mut cursor = 0;
        while cursor < self.queue.len() {
            let from = self.queue[cursor];
            cursor += 1;
            let edge = if from == root {
                new
            } else {
                self.assigned[from]
            };
            for &(_, mut slot) in &self.edges[edge..self.next(edge)] {
                if self.parent[slot] != FREE {
                    continue;
                }
                self.parent[slot] = from;
                if self.assigned[slot] == FREE {
                    while self.parent[slot] != root {
                        self.assigned[slot] = self.assigned[self.parent[slot]];
                        slot = self.parent[slot];
                    }
                    self.assigned[slot] = new;
                    return true;
                }
                self.queue.push(slot);
            }
        }
        false
    }
}

use crate::api::search_engine::HighlightConfig;
use tantivy::tokenizer::{TextAnalyzer, TokenStream};
use tantivy_fst::{Automaton, Regex};

/// Scan the stored line, since the term-density snippet can be far away from
/// the only valid window. Match the same DFAs even beyond the flat term cap.
pub(crate) fn snippet(
    text: &str,
    mut analyzer: TextAnalyzer,
    patterns: &[Regex],
    gaps: &[u32],
    hl: &HighlightConfig,
) -> Option<String> {
    let mut window = Window::default();
    let mut tokens = Vec::new();
    let mut stream = analyzer.token_stream(text);
    while let Some(token) = stream.next() {
        for (slot, pattern) in patterns.iter().enumerate() {
            let state = token
                .text
                .bytes()
                .fold(pattern.start(), |s, b| pattern.accept(&s, b));
            if pattern.is_match(&state) {
                let pos = token.position as u32;
                window.edges.push((pos, slot));
                if tokens.last().is_none_or(|&(p, _, _)| p != pos) {
                    tokens.push((pos, token.offset_from, token.offset_to));
                }
            }
        }
    }
    window.edges.sort_unstable();
    let mut minimum = 0;
    let mut ranges = Vec::new();
    while window.find(gaps, minimum) {
        window.assigned.sort_unstable();
        for &edge in &window.assigned {
            let pos = window.edges[edge].0;
            let (_, from, to) = tokens[tokens.binary_search_by_key(&pos, |t| t.0).ok()?];
            ranges.push((from, to));
            minimum = pos + 1;
        }
    }
    let &(first, _) = ranges.first()?;
    let last = ranges[gaps.len()].1;
    let budget = hl.max_chars as usize;
    let context = budget.saturating_sub(text[first..last].chars().count()) / 2;
    let mut cursor = text[..first]
        .char_indices()
        .rev()
        .take(context)
        .last()
        .map_or(first, |p| p.0);
    let end = text[cursor..]
        .char_indices()
        .nth(budget)
        .map_or(text.len(), |p| cursor + p.0)
        .max(last);
    let mut html = String::new();
    for (from, to) in ranges {
        if to > end {
            break;
        }
        html.push_str(&htmlescape::encode_minimal(&text[cursor..from]));
        html.push_str(&hl.highlight_prefix);
        html.push_str(&htmlescape::encode_minimal(&text[from..to]));
        html.push_str(&hl.highlight_postfix);
        cursor = to;
    }
    html.push_str(&htmlescape::encode_minimal(&text[cursor..end]));
    Some(html)
}
