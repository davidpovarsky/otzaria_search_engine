use search_engine::api::search_engine::*;
use std::collections::HashMap;

fn search(
    engine: &SearchEngine,
    query: &str,
    distance: u32,
    options: HashMap<String, HashMap<String, bool>>,
) -> SearchPageResult {
    engine
        .advanced_page(
            search_engine::advanced::AdvancedQuery {
                query: query.into(),
                distance,
                search_options: options,
                any_order: true,
                ..Default::default()
            },
            1100,
            0,
            ResultsOrder::Catalogue,
            None,
        )
        .unwrap()
}

fn add(engine: &mut SearchEngine, id: usize, line: &str) {
    engine
        .add_document(
            id as u64, "ספר", "א", "/test", line, 0, false, "fixture", None, None, None,
        )
        .unwrap();
}

#[test]
fn schema_four_reversal_and_distance() {
    let dir = tempfile::tempdir().unwrap();
    let path = match std::env::var("UNORDERED_PINNED_INDEX") {
        Ok(path) => path,
        Err(_) => {
            let path = dir.path().to_str().unwrap();
            let mut engine = SearchEngine::new(path);
            for (i, line) in ["גדול אור", "אור גדול", "גדול קטן אור", "אור"]
                .iter()
                .enumerate()
            {
                add(&mut engine, i, line);
            }
            engine.commit().unwrap();
            path.into()
        }
    };
    let info = check_index_compatibility(path.clone());
    assert!(info.compatible);
    assert_eq!(info.found_schema_version, Some(4));
    assert_eq!(info.required_schema_version, 4);
    let engine = SearchEngine::new(&path);
    for (distance, expected) in [(0, 2), (1, 3)] {
        let page = search(&engine, "אור גדול", distance, HashMap::new());
        assert_eq!(page.total_count, expected);
        assert_eq!(page.results[0].id, 0);
        assert_eq!(page.results[0].text.matches("<font color=red>").count(), 2);
        assert!(!page.truncated);
    }
}

// Brute force by query slot, deliberately independent of the postings/window algorithm.
fn possible(text: &[&str], query: &[&str], used: usize, span: usize) -> bool {
    let Some((&word, rest)) = query.split_first() else {
        let first = used.trailing_zeros();
        let last = usize::BITS - 1 - used.leading_zeros();
        return (last - first) as usize <= span;
    };
    text.iter().enumerate().any(|(i, &token)| {
        used & (1 << i) == 0
            && (word == token || (word == "בית" && token == "בבית"))
            && possible(text, rest, used | (1 << i), span)
    })
}

fn sequences(alphabet: &[&'static str], len: usize) -> Vec<Vec<&'static str>> {
    (0..alphabet.len().pow(len as u32))
        .map(|mut n| {
            (0..len)
                .map(|_| {
                    let token = alphabet[n % alphabet.len()];
                    n /= alphabet.len();
                    token
                })
                .collect()
        })
        .collect()
}

#[test]
fn exhaustive_hebrew_assignments() {
    let dir = tempfile::tempdir().unwrap();
    let mut engine = SearchEngine::new(dir.path().to_str().unwrap());
    let lines = sequences(&["בית", "בבית", "אור", "קטן"], 5);
    for (i, line) in lines.iter().enumerate() {
        add(&mut engine, i, &line.join(" "));
    }
    engine.commit().unwrap();
    for n in 2..=4 {
        for words in sequences(&["בית", "בבית", "אור"], n) {
            let options: HashMap<_, _> = words
                .iter()
                .enumerate()
                .filter(|(_, w)| **w == "בית")
                .map(|(i, _)| {
                    (
                        format!("בית_{i}"),
                        HashMap::from([("קידומות דקדוקיות".into(), true)]),
                    )
                })
                .collect();
            for distance in 0..=2 {
                let page = search(&engine, &words.join(" "), distance as u32, options.clone());
                let expected: Vec<_> = lines
                    .iter()
                    .enumerate()
                    .filter(|(_, text)| possible(text, &words, 0, (n - 1) * (distance + 1)))
                    .map(|(i, _)| i as u64)
                    .collect();
                let actual: Vec<_> = page.results.iter().map(|hit| hit.id).collect();
                assert_eq!(actual, expected, "{words:?}, gap {distance}");
                assert_eq!(page.total_count as usize, expected.len());
                assert!(!page.truncated);
            }
        }
    }
}

fn request(query: &str) -> search_engine::advanced::AdvancedQuery {
    search_engine::advanced::AdvancedQuery {
        query: query.into(),
        any_order: true,
        ..Default::default()
    }
}

#[test]
fn reversed_snippets_ignore_strays_and_find_late_matches() {
    let dir = tempfile::tempdir().unwrap();
    let mut engine = SearchEngine::new(dir.path().to_str().unwrap());
    add(&mut engine, 1, "אור קטן גדול אור קטן גדול");
    add(
        &mut engine,
        2,
        &format!("{}גדול אור", "אור קטן ".repeat(320)),
    );
    engine.commit().unwrap();
    let page = engine
        .advanced_page(request("אור גדול"), 2, 0, ResultsOrder::Catalogue, None)
        .unwrap();
    assert_eq!(page.total_count, 2);
    for hit in page.results {
        assert_eq!(hit.text.matches("<font color=red>").count(), 2);
        assert!(hit
            .text
            .contains("<font color=red>גדול</font> <font color=red>אור</font>"));
    }
}

#[test]
fn spacing_scopes_thresholds_and_exclusions() {
    let dir = tempfile::tempdir().unwrap();
    let mut engine = SearchEngine::new(dir.path().to_str().unwrap());
    for (id, line) in [
        "גדול אור קטן בית",
        "אור גדול בית קטן",
        "גדול רחוק אור",
        "אור",
    ]
    .iter()
    .enumerate()
    {
        add(&mut engine, id, line);
    }
    engine.commit().unwrap();
    let count = |q| engine.advanced_count(q).unwrap().count;
    let mut q = request("אור גדול");
    q.custom_spacing.insert("0-1".into(), "0".into());
    assert_eq!(count(q), 1);
    for scope in [SearchScope::SameParagraph, SearchScope::SameSection] {
        let mut q = request("אור גדול");
        q.scope = scope;
        assert_eq!(count(q), 3);
    }
    for (mode, expected) in [
        (WordMatchMode::AnyWord, 4),
        (WordMatchMode::MostWords, 3),
        (WordMatchMode::AtLeast, 3),
    ] {
        let mut q = request("אור גדול");
        q.word_match_mode = Some(mode);
        q.word_match_count = Some(2);
        assert_eq!(count(q), expected);
    }
    let mut q = request("אור גדול");
    q.negative_query = "בית קטן".into();
    assert_eq!(count(q), 0);
    let mut q = request("אור גדול");
    q.negative_query = "בית קטן".into();
    q.negative_custom_spacing.insert("0-1".into(), "0".into());
    assert_eq!(count(q), 1);
}

#[test]
fn overlapping_alternatives_and_total_window() {
    let dir = tempfile::tempdir().unwrap();
    let mut engine = SearchEngine::new(dir.path().to_str().unwrap());
    for (id, line) in [
        "אור",
        "אור בית",
        "אור קטן קטן בית גדול",
        "גדול בית קטן קטן קטן אור",
        "בית גדול אור",
        "אור אור",
    ]
    .iter()
    .enumerate()
    {
        add(&mut engine, id, line);
    }
    engine.commit().unwrap();
    let mut q = request("בית אור");
    q.alternative_words.insert(0, vec!["אור".into()]);
    assert_eq!(engine.advanced_count(q).unwrap().count, 2);
    let mut q = request("אור גדול בית");
    q.distance = 1;
    let page = engine
        .advanced_page(q, 10, 0, ResultsOrder::Relevance, None)
        .unwrap();
    assert_eq!(page.total_count, 2);
    assert_eq!(page.results[0].id, 4);
    assert_eq!(page.results[1].id, 2);
    let mut q = request("אור גדול בית");
    q.distance = u32::MAX;
    assert_eq!(engine.advanced_count(q).unwrap().count, 3);
}

#[test]
fn display_patterns_can_paint_reversed_variants() {
    let dir = tempfile::tempdir().unwrap();
    let mut engine = SearchEngine::new(dir.path().to_str().unwrap());
    add(&mut engine, 1, "גדול אור");
    engine.commit().unwrap();
    for index in [None, Some(&engine)] {
        let mut q = request("בית גדול");
        q.alternative_words.insert(0, vec!["אור".into()]);
        let pattern = q.highlight_pattern(index).unwrap().unwrap();
        let re = fancy_regex::Regex::new(&pattern.combined_pattern).unwrap();
        assert_eq!(re.find_iter("גדול אור").count(), 2);
        let mut q = request("אור גדול");
        q.custom_spacing.insert("0-1".into(), "0".into());
        let ordered = q.highlight_pattern(index).unwrap().unwrap();
        let re = fancy_regex::Regex::new(&ordered.combined_pattern).unwrap();
        assert!(!re.is_match("גדול אור").unwrap());
    }
}

#[test]
fn negative_truncation_propagates_to_every_collector() {
    let dir = tempfile::tempdir().unwrap();
    let mut engine = SearchEngine::new(dir.path().to_str().unwrap());
    let mut words = String::new();
    for a in 'א'..='ת' {
        for b in 'א'..='ת' {
            for c in 'א'..='ת' {
                words.push_str(&format!("א{a}{b}{c} {a}א{b}{c} "));
            }
        }
    }
    add(&mut engine, 1, &words);
    // No א here: whichever terms the capped expansion keeps, and however the
    // writer splits documents into segments, this line is never excluded.
    add(&mut engine, 2, "גדול בית");
    engine.commit().unwrap();
    let query = || {
        let mut q = request("בית גדול");
        q.negative_query = "א".into();
        q.negative_search_options
            .insert("א_0".into(), HashMap::from([("חלק ממילה".into(), true)]));
        q
    };
    let page = engine
        .advanced_page(query(), 1, 0, ResultsOrder::Catalogue, None)
        .unwrap();
    assert_eq!(page.total_count, 1);
    assert!(page.truncated);
    assert!(engine.advanced_count(query()).unwrap().truncated);
    assert!(engine.advanced_book_counts(query()).unwrap().truncated);
    assert!(
        engine
            .advanced_facet_counts(query(), "/".into())
            .unwrap()
            .truncated
    );
}
