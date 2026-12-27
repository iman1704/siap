# `search`

Source: `src/search.rs`

## Purpose

Ranks tasks for the `/` Search view. It turns a typed query into a relevance
score per task, so results order by how well they match instead of by
taskwarrior urgency alone.

## What it handles

- Splits the query on whitespace. Every word must match at least one field,
  but words may match different fields (`nadia work` can hit a description
  and a project).
- Searches four fields in priority order, weighted so each step down counts
  half as much: description (8), project (4), tags (2), ID (1).
- Grades each match: exact, prefix, word-start, substring, then fuzzy. The
  fuzzy fallback uses `nucleo-matcher` (the fzf scoring engine), and its own
  score orders otherwise-equal fuzzy matches.
- Uses the best field per word; a tag hits the best of the task's tags.
- Matches ID against the short numeric ID (exact, prefix, substring) and the
  UUID (exact or prefix), case-insensitively.
- Sums word scores into one task score. Any unmatched word drops the task.
- Treats a blank or whitespace-only query as "no filter" (`None`).

Weights and grades multiply, so a strong match in a lower-priority field can
outrank a weak fuzzy match in a higher-priority one, while an exact
description match always wins.

## What it does not handle

- No ordering tiebreak. Callers sort by score, then their view fallback
  (urgency descending for open results, recency for the completed tail);
  empty queries skip scoring entirely.
- No UI, query text, caret, or view state. Those live in `src/main.rs`.
- No caching, indexing, or background work across calls. Each caller parses
  the query and scores the current in-memory task list; `score` lowercases
  the document's fields once per call and reuses those copies for every
  query word, but does not cache lowercased task text between calls.
- No annotations, due dates, priorities, or sections. Only the four fields
  above are searchable.

## Dependencies

- `nucleo-matcher` — fuzzy pattern parsing and scoring, and the reusable
  `Matcher` scratch space.

## Public API

```rust
pub(crate) struct Doc<'a> {
    pub desc: &'a str,
    pub project: &'a str,
    pub tags: &'a [String],
    pub short_id: Option<u32>,
    pub uuid: &'a str,
}

pub(crate) struct Query { /* parsed words */ }

impl Query {
    pub(crate) fn parse(raw: &str) -> Option<Query>;
    pub(crate) fn score(&self, doc: Doc<'_>, matcher: &mut Matcher) -> Option<u64>;
}
```

- `Doc` is a borrowed view of the searchable fields of one task; `main`
  builds it from `Task`.
- `parse` returns `None` for a blank query. Each word keeps its lowercased
  text and a `nucleo-matcher` pattern.
- `score` returns a relevance score for one document, or `None` when a query
  word matches no field. Higher is better. It prepares lowercased copies of
  the document fields (and the short-ID string) once, then scores every word
  against those copies, avoiding per-word lowercasing/reformatting while
  keeping the same ranking.

## Example

```rust
let query = search::Query::parse("nadia work").expect("non-blank query");
let mut matcher = Matcher::new(Config::DEFAULT);
let hit = Doc {
    desc: "Reply to Nadia",
    project: "work",
    tags: &[],
    short_id: Some(3),
    uuid: "mock-uuid-003",
};
assert!(query.score(hit, &mut matcher).is_some());
```
