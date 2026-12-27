//! Field-aware ranking for the `/` Search view. Overview: `docs/search.md`.
//! Every query word must match some field (different words may match different
//! fields); match quality tier × field weight is summed per word.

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
    text: String,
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
        let prepared = PreparedDoc::new(doc);
        let mut total = 0u64;
        for word in &self.words {
            total += u64::from(word.score(&prepared, matcher)?);
        }
        Some(total)
    }
}

/// Lowercased field copies shared by every query word in one `score` call.
struct PreparedDoc<'a> {
    raw: Doc<'a>,
    desc: String,
    project: String,
    tags: Vec<String>,
    short_id: Option<String>,
    uuid: String,
}

impl<'a> PreparedDoc<'a> {
    fn new(raw: Doc<'a>) -> Self {
        PreparedDoc {
            desc: raw.desc.to_lowercase(),
            project: raw.project.to_lowercase(),
            tags: raw.tags.iter().map(|tag| tag.to_lowercase()).collect(),
            short_id: raw.short_id.map(|id| id.to_string()),
            uuid: raw.uuid.to_lowercase(),
            raw,
        }
    }
}

impl Word {
    fn score(&self, doc: &PreparedDoc<'_>, matcher: &mut Matcher) -> Option<u32> {
        let mut best = 0;

        if let Some(q) = text_quality(doc.raw.desc, &doc.desc, &self.text, &self.pattern, matcher) {
            best = best.max(W_DESC * q);
        }
        if let Some(q) = text_quality(
            doc.raw.project,
            &doc.project,
            &self.text,
            &self.pattern,
            matcher,
        ) {
            best = best.max(W_PROJECT * q);
        }
        let tag_q = doc
            .raw
            .tags
            .iter()
            .zip(&doc.tags)
            .filter_map(|(tag, lower)| text_quality(tag, lower, &self.text, &self.pattern, matcher))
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
fn text_quality(
    raw: &str,
    lower: &str,
    word: &str,
    pattern: &Pattern,
    matcher: &mut Matcher,
) -> Option<u32> {
    if lower == word {
        return Some(Q_EXACT);
    }
    if lower.starts_with(word) {
        return Some(Q_PREFIX);
    }
    if contains_word_start(lower, word) {
        return Some(Q_WORD);
    }
    if lower.contains(word) {
        return Some(Q_SUBSTRING);
    }

    let mut buf = Vec::new();
    pattern
        .score(Utf32Str::new(raw, &mut buf), matcher)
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
fn id_quality(doc: &PreparedDoc<'_>, word: &str) -> Option<u32> {
    let mut best = 0;

    if let Some(id) = doc.short_id.as_deref() {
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

    let uuid_q = if doc.uuid == word {
        Q_EXACT
    } else if doc.uuid.starts_with(word) {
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
    fn field_weights_order() {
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
    fn words_match_across_fields() {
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
}
