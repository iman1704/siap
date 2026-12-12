//! Field-aware ranking for the `/` Search view.
//!
//! A query is split into whitespace-separated words. Every word must match
//! at least one task field, but different words may match different fields,
//! so `nadia work` finds a task whose description says "Reply to Nadia" and
//! whose project is `work`.
//!
//! Each word/field match gets a quality tier (exact, prefix, word-start,
//! substring, fuzzy) and that quality is multiplied by the field's weight.
//! The task score is the sum of each word's best field score. Field weights
//! go description > project > tags > ID, so a strong match in a lower-priority
//! field can still outrank a weak fuzzy match in a higher-priority one.
//!
//! Fuzzy matching stays on `nucleo-matcher` (the same engine as fzf). The
//! engine's own score orders otherwise-equal fuzzy matches.

use nucleo_matcher::pattern::{AtomKind, CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Matcher, Utf32Str};

/// Field weights: each step down halves a match's contribution.
const W_DESC: u32 = 8;
const W_PROJECT: u32 = 4;
const W_TAGS: u32 = 2;
const W_ID: u32 = 1;

/// One tier is wider than the largest fuzzy score a single word can produce
/// (`u16::MAX`), so a better tier always wins within the same field weight.
const TIER_STEP: u32 = 1 << 16;

const Q_EXACT: u32 = 5 * TIER_STEP;
const Q_PREFIX: u32 = 4 * TIER_STEP;
const Q_WORD: u32 = 3 * TIER_STEP;
const Q_SUBSTRING: u32 = 2 * TIER_STEP;
const Q_FUZZY: u32 = TIER_STEP;

/// The searchable fields of one task. `main` converts its `Task` into this
/// borrowed view so this module stays independent of the app model.
pub(crate) struct Doc<'a> {
    pub desc: &'a str,
    pub project: &'a str,
    pub tags: &'a [String],
    pub short_id: Option<u32>,
    pub uuid: &'a str,
}

/// A parsed query. `Query::parse` returns `None` for a blank query, which
/// tells callers to keep matching everything.
pub(crate) struct Query {
    words: Vec<Word>,
}

struct Word {
    /// Query word, lowercased for the substring/tier checks.
    text: String,
    /// Original-cased word for the fuzzy engine (it handles case folding).
    pattern: Pattern,
}

impl Query {
    /// Split `raw` into whitespace-separated words. `None` means no filter.
    pub(crate) fn parse(raw: &str) -> Option<Self> {
        let words: Vec<Word> = raw
            .split_whitespace()
            .map(|word| Word {
                text: word.to_lowercase(),
                // Literal fuzzy atom: task queries have no special syntax, so
                // `!`, `^`, and `$` search as text instead of operators.
                pattern: Pattern::new(
                    word,
                    CaseMatching::Ignore,
                    Normalization::Smart,
                    AtomKind::Fuzzy,
                ),
            })
            .collect();
        (!words.is_empty()).then_some(Query { words })
    }

    /// Relevance score; `None` when any word fails to match a field.
    /// Higher is better, and equal scores fall back to the caller's tiebreak.
    pub(crate) fn score(&self, doc: Doc<'_>, matcher: &mut Matcher) -> Option<u64> {
        let mut total = 0u64;
        for word in &self.words {
            total += u64::from(word.score(&doc, matcher)?);
        }
        Some(total)
    }
}

impl Word {
    /// Best weighted quality across the four fields.
    fn score(&self, doc: &Doc<'_>, matcher: &mut Matcher) -> Option<u32> {
        let mut best = 0;

        if let Some(q) = text_quality(doc.desc, &self.text, &self.pattern, matcher) {
            best = best.max(W_DESC * q);
        }
        if let Some(q) = text_quality(doc.project, &self.text, &self.pattern, matcher) {
            best = best.max(W_PROJECT * q);
        }
        let tag_q = doc
            .tags
            .iter()
            .filter_map(|tag| text_quality(tag, &self.text, &self.pattern, matcher))
            .max();
        if let Some(q) = tag_q {
            best = best.max(W_TAGS * q);
        }
        if let Some(q) = id_quality(doc, &self.text) {
            best = best.max(W_ID * q);
        }

        (best > 0).then_some(best)
    }
}

/// Quality of `word` inside a text field: exact, prefix, word-start,
/// substring, then fuzzy fallback.
fn text_quality(hay: &str, word: &str, pattern: &Pattern, matcher: &mut Matcher) -> Option<u32> {
    let lower = hay.to_lowercase();
    if lower == word {
        return Some(Q_EXACT);
    }
    if lower.starts_with(word) {
        return Some(Q_PREFIX);
    }
    if contains_word_start(&lower, word) {
        return Some(Q_WORD);
    }
    if lower.contains(word) {
        return Some(Q_SUBSTRING);
    }

    let mut buf = Vec::new();
    pattern
        .score(Utf32Str::new(hay, &mut buf), matcher)
        .map(|score| Q_FUZZY + score.min(u32::from(u16::MAX)))
}

/// True when `hay` contains `word` at the start of a word, so `nadia`
/// scores above a plain substring inside another word.
fn contains_word_start(hay: &str, word: &str) -> bool {
    hay.match_indices(word).any(|(i, _)| {
        !hay[..i]
            .chars()
            .next_back()
            .is_some_and(char::is_alphanumeric)
    })
}

/// ID quality: short-ID exact/prefix/substring plus a UUID exact/prefix.
fn id_quality(doc: &Doc<'_>, word: &str) -> Option<u32> {
    let mut best = 0;

    if let Some(id) = doc.short_id {
        let id = id.to_string();
        let q = if id == word {
            Q_EXACT
        } else if id.starts_with(word) {
            Q_PREFIX
        } else if id.contains(word) {
            Q_SUBSTRING
        } else {
            0
        };
        best = best.max(q);
    }

    let uuid = doc.uuid.to_lowercase();
    let uuid_q = if uuid == word {
        Q_EXACT
    } else if uuid.starts_with(word) {
        Q_PREFIX
    } else {
        0
    };
    best = best.max(uuid_q);

    (best > 0).then_some(best)
}

#[cfg(test)]
mod tests {
    use super::*;
    use nucleo_matcher::Config;

    fn doc<'a>(
        desc: &'a str,
        project: &'a str,
        tags: &'a [String],
        short_id: Option<u32>,
        uuid: &'a str,
    ) -> Doc<'a> {
        Doc {
            desc,
            project,
            tags,
            short_id,
            uuid,
        }
    }

    fn score(query: &str, doc: Doc<'_>) -> Option<u64> {
        let mut matcher = Matcher::new(Config::DEFAULT);
        Query::parse(query)?.score(doc, &mut matcher)
    }

    #[test]
    fn field_weights_follow_description_project_tags_id() {
        let tags = ["42".to_string()];
        let desc = score("42", doc("42", "x", &[], None, "x")).unwrap();
        let project = score("42", doc("x", "42", &[], None, "x")).unwrap();
        let tags = score("42", doc("x", "", &tags, None, "x")).unwrap();
        let id = score("42", doc("x", "", &[], Some(42), "x")).unwrap();
        assert!(
            desc > project && project > tags && tags > id,
            "description > project > tags > ID: {desc} > {project} > {tags} > {id}"
        );
    }

    #[test]
    fn quality_tiers_rank_exact_before_prefix_word_substring_fuzzy() {
        let exact = score("nadia", doc("nadia", "", &[], None, "x")).unwrap();
        let prefix = score("nadia", doc("nadia replies", "", &[], None, "x")).unwrap();
        let word = score("nadia", doc("reply to nadia", "", &[], None, "x")).unwrap();
        let substring = score("nadia", doc("xnadia", "", &[], None, "x")).unwrap();
        let fuzzy = score(
            "nadia",
            doc("never ask during idle alpha", "", &[], None, "x"),
        )
        .unwrap();
        assert!(
            exact > prefix && prefix > word && word > substring && substring > fuzzy,
            "tiers rank down: {exact} > {prefix} > {word} > {substring} > {fuzzy}"
        );
    }

    #[test]
    fn strong_project_match_beats_weak_fuzzy_description_match() {
        let project = score("nadia", doc("unrelated", "nadia", &[], None, "x")).unwrap();
        let fuzzy = score(
            "nadia",
            doc("never ask during idle alpha", "", &[], None, "x"),
        )
        .unwrap();
        assert!(
            project > fuzzy,
            "weighted quality lets an exact project match win: {project} > {fuzzy}"
        );
    }

    #[test]
    fn words_may_match_different_fields() {
        let hit = doc("Reply to Nadia", "work", &[], None, "x");
        assert!(
            score("nadia work", hit).is_some(),
            "description + project words match across fields"
        );
        let miss = doc("Reply to Nadia", "personal", &[], None, "x");
        assert!(
            score("nadia work", miss).is_none(),
            "every word is required"
        );
    }

    #[test]
    fn id_quality_prefers_exact_then_prefix_then_substring() {
        let exact = score("3", doc("x", "", &[], Some(3), "x")).unwrap();
        let prefix = score("3", doc("x", "", &[], Some(30), "x")).unwrap();
        let substring = score("3", doc("x", "", &[], Some(13), "x")).unwrap();
        assert!(
            exact > prefix && prefix > substring,
            "ID tiers rank down: {exact} > {prefix} > {substring}"
        );
    }

    #[test]
    fn uuid_prefix_still_matches() {
        assert!(score("mock", doc("x", "", &[], None, "mock-uuid-001")).is_some());
    }

    #[test]
    fn blank_query_is_no_filter() {
        assert!(Query::parse("   ").is_none());
    }
}
