//! Native advanced requests. Keep the generated Flutter API source compatible.
use crate::api::search_engine::{
    generate_highlight_pattern, HighlightPattern, SearchEngine, SearchScope, WordMatchMode,
};
use std::collections::HashMap;

impl Default for SearchScope {
    fn default() -> Self {
        Self::WordDistance
    }
}

#[derive(Default)]
pub struct AdvancedQuery {
    pub query: String,
    pub negative_query: String,
    pub facets: Vec<String>,
    pub distance: u32,
    pub negative_distance: u32,
    pub custom_spacing: HashMap<String, String>,
    pub negative_custom_spacing: HashMap<String, String>,
    pub alternative_words: HashMap<u32, Vec<String>>,
    pub negative_alternative_words: HashMap<u32, Vec<String>>,
    pub search_options: HashMap<String, HashMap<String, bool>>,
    pub negative_search_options: HashMap<String, HashMap<String, bool>>,
    pub match_nikud: bool,
    pub match_taamim: bool,
    pub scope: SearchScope,
    pub negative_scope: SearchScope,
    pub word_match_mode: Option<WordMatchMode>,
    pub word_match_count: Option<u32>,
    /// Only for all words in word-distance scope without custom spacing.
    /// Exclusions then use their own distance, scope and spacing.
    pub any_order: bool,
}

impl AdvancedQuery {
    pub fn uses_any_order(&self) -> bool {
        self.any_order
            && self.custom_spacing.is_empty()
            && matches!(self.scope, SearchScope::WordDistance)
            && matches!(self.word_match_mode, None | Some(WordMatchMode::All))
    }

    /// Display-only regex for an opened book. The reader paints individual
    /// variants in either order. Only the scorer and snippets verify windows.
    pub fn highlight_pattern(
        self,
        index: Option<&SearchEngine>,
    ) -> anyhow::Result<Option<HighlightPattern>> {
        let unordered = self.uses_any_order();
        let mut pattern = match index {
            Some(engine) => engine.generate_index_highlight_pattern(
                self.query,
                self.distance,
                self.custom_spacing,
                self.alternative_words,
                self.search_options,
            )?,
            None => generate_highlight_pattern(
                self.query,
                self.distance,
                self.custom_spacing,
                self.alternative_words,
                self.search_options,
            ),
        };
        if let Some(p) = &mut pattern {
            if unordered && p.word_patterns.len() > 1 {
                p.combined_pattern = format!("(?:{})", p.word_patterns.join("|"));
            }
        }
        Ok(pattern)
    }
}
