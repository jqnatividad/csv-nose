# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [2.0.1] - 2026-11-29

### Fixed

- A byte- or record-limited sample that ended exactly at the end of a record dropped that complete record as if it were cut off ([#75](https://github.com/jqnatividad/csv-nose/issues/75) regression in 2.0.0). When it was the only data row, sniffing failed: `# exported data\n1,2,3\n4,5,6\n` with `-b 21` reported "No valid dialect found". The trim now checks whether the next byte is a line break, and keeps the sample as is if it is, unless the sample ends inside a double-quoted field (an odd number of `"`), where that line break belongs to the field and the half-record is still dropped. No benchmark corpus file changes at default sampling, `--all`, or 8/64/256 KiB byte samples
- A blank structural-preamble row such as ` ,, ` above the data was taken as the header ([#67](https://github.com/jqnatividad/csv-nose/issues/67) rule), giving blank field names and an extra column. A row is now promoted to header only if at least one of its cells is non-blank
- The `SampleSize::Bytes` documentation now states when the sample is kept as read: no line break, a cut that would remove more than half of it, or UTF-16 input

## [2.0.0] - 2026-11-29

### Breaking changes

The API is unchanged, but sniffed output can differ in ways callers may depend on:

- `fields`, `types` and `num_fields` now always have the same length (see Changed). Callers that matched `fields` to the header row's width can see extra generated `field_N` names
- Reported `num_preamble_rows`, `has_header_row` and `fields` change on some messy files: a lone header row of a different width is now taken as the header (#67), and a ragged table is no longer reported as mostly preamble (#79)
- `Sniffer::quote()` now restricts the candidates even without `Sniffer::delimiter()`
- The `§` delimiter candidate is removed, and the CLI's `--delimiter` / `--quote` reject non-ASCII and multi-character values instead of silently truncating them

### Performance

- The double-quote region statistics behind the quoted-delimiter demotion (trusted boundary separators, per-delimiter inside/outside counts, and the smallest trusted boundary field count) depend only on the sample, but every candidate dialect recomputed them with several full passes over the sample. They are now computed once per sniff and shared by every candidate; the inside/outside counts take one pass for all delimiters, and the two other statistics share one trusted-separator scan
- That work, and the quote-boundary counts, now run alongside table parsing instead of before or after it: parsing keeps at most one thread busy per distinct parse (6 on the profiled test file), so on machines with more cores than that the extra work runs on threads that would otherwise sit idle
- Parsed tables store all their cells back to back in one string, with an offset per cell, instead of one `String` per cell. A large sample parses into millions of cells per candidate table, and allocating and freeing each one dominated parsing and memory: freeing the five unused candidate tables alone took ~20% of a 150 MB `--all` run
- Net effect of the above on a release build, measured against the code before these changes: `--all` on a 150 MB / 1.66M-row 8-column file drops from 2.96 s to 1.63 s (−45%) on 16 cores and from 9.2 s to 6.8 s (−27%) single-threaded (`RAYON_NUM_THREADS=1`); across 150 MB, 48 MB and 60 MB files, −31% to −47% on 16 cores, −32% to −43% on 4, and −22% to −35% on 1; `-b 10MiB` drops from 212 ms to 122 ms. Peak memory with `--all` falls by half or more: 3.23 → 1.53 GB on the 150 MB file, 2.11 → 1.01 GB on a 48 MB quoted file, and 2.13 → 0.58 GB (−73%) on a 60 MB file of small integers. Default sampling (100 records) is unchanged; its ~9 ms is dominated by process startup. Neither performance change alters output: each was verified byte-identical against the code immediately before it (all five benchmark suites, the JSON output for all 548 corpus files with default sampling and with `--all`, and the large test files, including at `RAYON_NUM_THREADS=1`). The timings above compare against the code before both, so they span the #67 and #68 output fixes, which do not affect speed

### Changed

- `fields`, `types` and `num_fields` in sniffed `Metadata` now always have the same length: the wider of the header row and the most common width of the data rows (the header row does not count toward that width, so it cannot decide a tie). Previously `types` used the data rows' modal width and `fields` the header row's width, so they could disagree (e.g. 3 field names but 2 types), and the CLI's verbose output silently dropped the extra columns. A header row shorter than the records is padded with generated `field_N` names; a detected header row wider than the records keeps every name and widens `num_fields` to match. (A header that structural preamble detection used to set aside as preamble is covered by the #67 entry under Fixed.) Across the 548 benchmark corpus files this changes 12 JSON outputs with default sampling and 13 with `--all`, all of which gain names or types and none of which lose one; `num_fields` changes for `phonography_lib.csv` (17 → 21) and, with `--all`, `file_multitable_more.csv` (9 → 10)
- Dialect tiebreaking is anchored to the top score: every candidate within 5% of the best gamma competes on delimiter priority, then quote priority, then gamma. The previous pairwise "within 5%" comparison was not transitive and could chain through successive close scores to a candidate well below the top (e.g. `\t` 1.00 → `;` 0.96 → `,` 0.92 picked `,`). No benchmark corpus file is affected

### Removed

- The section sign (`§`, `0xA7`) delimiter candidate. Input is transcoded to UTF-8 before parsing, where `§` is two bytes, and the `csv` reader splits on a single byte, so a `§`-delimited file could never be detected (or even parsed with `--delimiter §`). Candidates drop from 33 to 30; benchmark results are unchanged

### Fixed

- A byte-limited sample (`SampleSize::Bytes`, `-b`) usually ends in the middle of a record, and that cut-off fragment was parsed and scored as a short row ([#75](https://github.com/jqnatividad/csv-nose/issues/75)). On wide files the extra width change could flip the detected dialect: `S30out.csv` and `W44out.csv` detected `;`, which never occurs in them, at every sample size up to 24 KiB. When a read fills the sample and more input follows, the sample now ends at its last line break. A complete final record without a trailing newline is kept (the sample is only trimmed when more input is known to follow), as is a sample with no line break, one where the trim would drop more than half of it, and UTF-16 input. `SampleSize::Records` gets the same treatment when its byte estimate cuts a record; `SampleSize::All` is unchanged. Results:
  - **Byte samples:** at 8 KiB, 14 corpus files change delimiter, all to the annotated one and none away from it; at 64 KiB, 4 more. Neither size breaks a delimiter that was right before. `S30out.csv`/`W44out.csv` detect `,` at every size from 2 KiB to 24 KiB. Files no larger than the sample are byte-identical. Many outputs lose a spurious `flexible: true`
  - **Default sampling:** all five benchmark suites are identical. 4 of 548 JSON outputs change: small `avg_record_len` shifts, `data_gov_catalog.csv` no longer reported as ragged, and `dict.csv` now detected as GBK (annotated `gb2312`) instead of `windows-1252`, because the sample no longer ends halfway through a two-byte character. `--all` is identical
  - **Known limit:** on ragged parses, structural preamble detection can report a long preamble near the end of the table. The cut-off fragment used to mask this in byte samples (e.g. `diamonds.csv` at 256 KiB now reports 3629 preamble rows instead of 0), and default sampling already shows it (`file_field_delimiter_0x20.csv`, 83 rows); fixed by [#79](https://github.com/jqnatividad/csv-nose/issues/79), below. The CLI's URL sampling (`--features http`) fetches a byte range directly and is not trimmed yet
- A file of stacked tables with different widths could be reported with a delimiter that never occurs in it and one field, e.g. `S30out.csv` and `W44out.csv` with `--all` gave `;` ([#72](https://github.com/jqnatividad/csv-nose/issues/72)). Whenever a table wider than 100 fields was the most common width, the high-field penalty halved the real delimiter's score. That score was already near zero on the consistency term (tau_0 uses the absolute spread of field counts), so it fell below the uniform one-field parse shared by every absent delimiter. Candidates whose modal width is one field are now left out of the selection whenever some candidate parses to more than 50 fields with the width changing on at most 1 in 20 row boundaries, over at least 10 rows (wrongly split text changes width on most rows; stacked tables only between blocks). This also covers a delimiter that occurs only once or twice, such as one stray `;`. The exception is a candidate whose delimiter is among those wide parses' delimiters and that is one field on every record: there quoting merged the wide parse into one field, so a single column of `"x,x,…,x"` values stays one double-quoted field. A candidate that is one field on most rows only (e.g. stray apostrophes folding rows together under `'` quoting) gets no exception. The high-field penalty itself is unchanged, so a uniform wrong parse still cannot outscore the real delimiter: e.g. a headerless `id<TAB>v1,…,v120` file stays tab-delimited, and one or two long lines of prose stay one field. Both files now detect `,` with `--all`, with `-n 100…302`, and (with the #75 fix below) at every byte sample size tested, 2 KiB to 256 KiB; the rest of the corpus is byte-identical, including all five benchmark suites, and long single-column prose still stays one field. Known limits: a steady narrow parse of another delimiter (e.g. an `R&D` cell in every row) can still beat a wide stacked table ([#76](https://github.com/jqnatividad/csv-nose/issues/76)); many short stacked tables, where widths change on more than 1 in 20 rows, still fail; `num_fields` still follows whichever table dominates the sample; and a column-aligned table with exactly two spaces between columns now detects space (with empty fields between) instead of one column
- On a ragged parse, structural preamble detection could report most of the table as preamble ([#79](https://github.com/jqnatividad/csv-nose/issues/79)). It took the first row of the most common width from which at least 80% of the remaining rows had that width. When that width is scattered through the table, the condition only holds near the end, so e.g. `file_field_delimiter_0x20.csv` reported 83 of 84 rows as preamble and `diamonds.csv` at `-b 262144` reported 3629. The preamble now ends at the first row of the most common width; if the 80% condition does not hold from there, there is no structural preamble. Delimiter, quote and all five benchmark suites are unchanged. Only files whose reported preamble held rows of the table's own width change: 8 of 548 with default sampling, 10 with `--all`, and 10/10/11 at 8/64/256 KiB byte samples
  - **Headers recovered:** `test052.csv` (header, two stray `#` rows, then data: preamble 3 → 0), `linodef_bueditor_button.csv` (4 → 0), `file_quotation_char_0x27.csv` (43 → 0), and `file_field_delimiter_0x2C_0x20.csv` at 8 KiB (30 → 0) now report their real header. `limesurvey_survey_94328.csv` reports its first table, 35 fields with its header, instead of 57 preamble rows and one field
  - **Preamble dropped to the comment rows or 0:** `file_field_delimiter_0x20.csv` (83 → 0), `baselog.csv` (71 → 0), `artists.csv` (up to 1474 → 0), `diamonds.csv` at 256 KiB (3629 → 0), `weapondef.csv` (67 → its 35 comment rows), `events-listing.csv` (2 → 0; its header is still not recognised as one)
  - **Known limits:** `iometeroutput.csv` keeps its 13-row preamble with default sampling and at 8 KiB, but reports 0 with `--all`, 64 KiB and 256 KiB (previously 951, 281 and 951): from its first 56-field row, only about 78% of the remaining rows have 56 fields (832 of 1065 with `--all`), just under the 80% needed. And a non-tabular block that begins with a line of the table's width, e.g. a 5-field title line, 30 note lines, then a 5-column table, now reports no preamble: the title stays in the table, where it may be taken as the header; field counts cannot tell it apart from a header followed by stray rows, as in `test052.csv`
- A header row whose width differs from the data rows was reported as a one-row structural preamble, so `fields` came out as generated names or as the first data row ([#67](https://github.com/jqnatividad/csv-nose/issues/67)). This happens with trailing delimiters, R `write.table` headers that omit the row-name column, and missing or extra separators. When exactly one row is set aside, it is now taken as the header if it has at least two fields and no numbers or dates and the next row has a number or date. One-field title lines, titles containing numbers, and title lines above a text header stay preamble, and longer preambles are unchanged. Across the 548 benchmark corpus files this restores the header of 20 files with default sampling and 18 with `--all`; nothing else changes (delimiter, quote and all five benchmark suites are identical). `num_fields` grows where the header is wider than the data: `Batch_3250493_batch_results.csv` 28 → 30, `CalculusComponents.csv` 4 → 6, `JV_newsite_IBC_current_20110517.csv` 19 → 21, `set001.csv` 9 → 11, `row_more_sep_row0_col0.csv` 9 → 10, and (default sampling) `S30out.csv` / `W44out.csv` 301 → 302
- `Sniffer::quote()` was ignored unless `Sniffer::delimiter()` was also set; a forced quote now restricts the candidates on its own
- CLI `--delimiter` / `--quote` silently truncated a non-ASCII character to its low byte (`-d €` became `0xAC`, `¬`), and `--quote` used only the first character of a longer value. Both now require a single ASCII character (`--quote` also accepts `none`) and reject anything else with an error

## [1.4.0] - 2026-10-03

### Performance

- Pattern-specificity scoring matches each cell against a single per-thread `RegexSet` instead of up to 17 shared regexes in turn. The old loop ran on every cell of every candidate dialect from rayon workers, so text cells were scanned by every pattern and every thread contended on the shared regex cache pools. The lowest matching index of the set is the first match of the old ordered scan, so scores are unchanged ([#55](https://github.com/jqnatividad/csv-nose/pull/55))
- Candidate dialects that must produce identical tables now share a single parse: a quote character that never occurs in the sample quotes nothing (the same as no quoting), and every delimiter that never occurs yields the same one-field-per-line table. Table-wide statistics are computed once per shared parse and only the delimiter-dependent part of the score is recomputed per dialect. Every dialect is still scored, so selection sees the full candidate set. The winning table is moved rather than cloned ([#55](https://github.com/jqnatividad/csv-nose/pull/55))
- Metadata building no longer copies the winning table, and column types are inferred in one row-wise pass split across threads instead of one serial pass per column ([#55](https://github.com/jqnatividad/csv-nose/pull/55))
- `detect_cell_type` matches against per-thread clones of its regexes, so rayon workers no longer contend on shared cache pools ([#54](https://github.com/jqnatividad/csv-nose/pull/54))
- Net effect on a release build: sniffing an 82 MB file with `--all` drops from 7.6 s and ~9.3 GB peak memory to 1.6 s and ~1.1 GB, and the benchmark suites run 1.2×–2.4× faster. Detection results are byte-identical: all five benchmark suites give the same per-file outcome, and JSON output matches on all 543 corpus files with both default sampling and `--all`
- Trade-off: building the `RegexSet` adds a one-time cost of roughly 1–3 ms per process, so a single sniff of a small file with default sampling can be slightly slower than 1.3.0. The cost is paid once per process and amortized across files

### Changed

- Dependency updates, including `clap` 4.6.7, `thiserror` 2.0.21 and `encoding_rs` 0.8.42

**Full Changelog**: https://github.com/jqnatividad/csv-nose/compare/v1.3.0...v1.4.0

## [1.3.0] - 2026-09-03

### Added

- `Metadata.encoding` now reports the detected input encoding name, UTF-8 validity, and BOM presence. The plain-text, JSON, and CSV CLI formats expose the same information, while the existing `Metadata::new` and `EncodingInfo::new` signatures remain available for compatibility. Thanks to [@guitcastro](https://github.com/guitcastro) for the contribution ([#48](https://github.com/jqnatividad/csv-nose/pull/48), resolving [#44](https://github.com/jqnatividad/csv-nose/issues/44))

### Fixed

- `--format json` emitted invalid JSON and `--format csv` emitted invalid CSV for the most common dialect there is. The detected delimiter and quote characters were interpolated into both formats with no escaping, so a comma-delimited file injected a bare `,` into the CSV row and a `"`-quoted file injected an unbalanced `"` into both. A comma-delimited, `"`-quoted file — the overwhelming majority — produced a CSV data row that a parser reads as 4 fields against a 9-field header, and JSON that fails to parse at the `"quote"` key. Both now escape through the `escape_json`/`escape_csv` helpers already applied to the file path and, in verbose mode, to field names
- `Dialect.is_utf8` now reports whether the input was actually valid UTF-8. It was computed from the *transcoded* sample: `detect_and_transcode` runs first, and `encoding_rs::decode` always emits valid UTF-8 — substituting replacement characters for malformed input — so the check that followed saw valid UTF-8 no matter what was fed in. Every file, in every encoding, was reported as `is_utf8: true`, including through the CLI's plain, JSON and CSV output. Detection now runs on the original bytes, before transcoding
- `Dialect.is_utf8` no longer misreports a valid UTF-8 file when the sample boundary happens to split a multi-byte character. Samples are cut at a raw byte offset, so an incomplete trailing sequence is now accepted while a genuinely invalid sequence anywhere in the sample is still rejected. On the default `SampleSize::Records(100)` path this affected 3 of 20 synthetic files whose cut point swept a full row period. The tolerance is confined to the sniffer's sample path: the public `detect_encoding` and `is_utf8` stay strict, since an incomplete sequence at a real EOF is malformed rather than truncated. The field's documentation now also states plainly that it describes the *sample*, as every other field in `Metadata` does — invalid bytes beyond the sampled prefix are not seen

### New Contributors

- [@guitcastro](https://github.com/guitcastro) made their first contribution in [#48](https://github.com/jqnatividad/csv-nose/pull/48)

**Full Changelog**: https://github.com/jqnatividad/csv-nose/compare/v1.2.0...v1.3.0

## [1.2.0] - 2026-08-06

### Added

- Score a dialect candidate on its **all-modal window** when its field-count variance comes entirely from a non-tabular leading block. Files like `dd_Wickenburg_nobmp_623.csv` carry metadata lines (`$$veh_info`, `veh_indices=[...]`) above a perfectly uniform table; those rows inflate the population sigma so `tau_0 = 1/(1+2σ)` collapses and the true delimiter loses to a degenerate single-field parse. The window discards a guarded leading block plus at most one truncated trailing record, and because it is all-modal by construction `tau_0 = tau_1 = 1.0` is an exact identity rather than an approximation. Guard rails keep this from becoming a general "discard inconvenient rows" escape hatch: at least 2 and at most 25% of rows may be discarded, at least 5 must survive, and each discarded row must hold under 25% of the modal field count — which necessarily excludes every modal row, making a cascading trim structurally impossible

### Fixed

- `skip_preamble` no longer stops at a blank line inside a leading comment block. Blanks are buffered and committed as preamble only when a further comment line follows, so a trailing blank run before data is left in place (`#c\n\n\ndata` reports one preamble row, not three). Previously a single blank on line 2 of a file meant the rest of its comment header was scored as data, destroying uniformity for every candidate
- Space is penalised 0.45 rather than 0.75 below 5 parsed rows. A handful of rows does not provide enough repetition to distinguish a real space delimiter from incidental spacing between words. The threshold is measured in parsed rows rather than lines, and is set so that genuinely space-delimited short files remain eligible

### Changed

- Benchmark accuracy improvements (zero regressions across all five suites): POLLOCK 97.97% → 98.65%, CSV Wrangling 93.30% → 94.97%, CODEC 92.25% → 94.37%, MESSY 91.27% → 93.65% (W3C-CSVW unchanged at 99.55%). Recovered `weapondef.csv`, `dd_Wickenburg_nobmp_623.csv`, `memberList.csv` and `product_feed.csv`
- csv-nose now leads outright on **all five** benchmark suites on both success ratio and F1. Previously DuckDB's `sniff_csv` tied on the CODEC subset and narrowly led on MESSY; both now trail. Refreshed the `README.md` and `docs/ACCURACY.md` figures and ranking claims accordingly
- Documented the remaining benchmark failures in `docs/ACCURACY.md`, separating genuine limitations (whitespace-run delimiters, unquoted nested delimiters) from files that are degenerate, non-tabular, or carry dubious ground-truth annotations
- Replaced the packaging `exclude` with an explicit `include`. The denylist published local tooling to crates.io — `.claude/` (agents, settings, skills), `.serena/`, and `CLAUDE.md` were all in the 1.1.0 crate because anything not named was included by default. The published crate drops from 41 files to 28
- `tests/benchmark_accuracy.rs` is no longer published. It drives the CSVsniffer corpora, which are not redistributable here, and it panics rather than skipping when they are absent — so the 1.1.0 crate could not pass `cargo test` from its own packaged source. The packaged crate now runs 120 tests cleanly

- Relicensed from `MIT OR Apache-2.0` to **MIT only**, copyright datHere, Inc. Releases up to and including 1.1.0 remain available under their original dual-license terms
- Added `LICENSE-MIT`. `Cargo.toml` had always declared a license but no license text existed in the repository, so no license was shipped with the crate through 1.1.0

**Full Changelog**: https://github.com/jqnatividad/csv-nose/compare/v1.1.0...v1.2.0

## [1.1.0] - 2026-06-13

### Added

- Discount delimiters trapped inside double-quoted fields: a candidate delimiter whose occurrences all fall inside `"..."` regions is demoted (×0.5) when its own parse split on them (modal field count ≥ 2). The `csv` reader only honours `"` as a quote when it opens a field, so a delimiter inside a mid-field quoted value (e.g. `;` in `Field1,Field2,"Field;3;3;3"`) would otherwise inflate field/pattern scores and beat the true delimiter. A `modal_field_count() >= 2` guard leaves correctly-quoted single-column values like `"123,,456.789"` untouched. Quote regions are detected only at trusted field boundaries: the data edge, a line break, or a separator that is an actual generated delimiter candidate — a common delimiter (`,` `;` `\t` `|`) unconditionally, or another candidate (space `/` `#` `&` `^` `~` `§`) only when it shows consistent row structure. Non-candidate bytes (e.g. `:`) and literal quotes in unquoted content (e.g. inch marks like `5";6"`) never open a region, so a real delimiter is never wrongly demoted

### Changed

- Benchmark accuracy improvements (zero regressions across all five suites): POLLOCK 97.30% → 97.97%, CSV Wrangling 92.74% → 93.30%, CODEC 91.55% → 92.25%, MESSY 90.48% → 91.27% (W3C-CSVW unchanged at 99.55%). Refreshed the `README.md` and `docs/ACCURACY.md` figures accordingly

### Fixed

- Correct stale POLLOCK success ratio in `docs/BENCHMARK_DATASETS_INFO.md` (97.30% → 97.97%) and the pattern-specificity weights table in `docs/IMPLEMENTATION.md` (weights are keyed by regex pattern category in `src/tum/regexes.rs`, scored per cell — e.g. ISO date is 1.0, `alphanum` is 0.3, text fallback is 0.1)

**Full Changelog**: https://github.com/jqnatividad/csv-nose/compare/v1.0.2...v1.1.0

## [1.0.2] - 2026-05-30

### Fixed

- Correct dialect/table mismatch: when `find_best_dialect` selected a dialect other than the top-gamma one (via the within-5% delimiter/quote tiebreakers), `sniff_bytes` reused the cached `best_table` — parsed with a different dialect — for preamble detection, field names, and type inference. The cached table is now reused only when it was parsed with the selected dialect; otherwise the data is re-parsed with the selected dialect
- `score_all_dialects_with_best_table` now returns the dialect that produced the cached table, so the caller verifies identity directly instead of relying on `scores` ordering and sort stability
- Make `read_sample` tolerant of short reads: `Read::read` may return fewer bytes than requested even when more data is available (pipes, `BufReader` boundaries), which could silently truncate the sample. A new `fill()` helper loops until the buffer is full or EOF (retrying on `Interrupted`) and is used by both the `Bytes` and `Records` branches
- Cap the `SampleSize::Records` sample at `MAX_RECORDS_BYTES`: the follow-up read was bounded per-read rather than against remaining capacity, so the buffer could grow to roughly twice the documented 100 MB cap

### Changed

- Drop the unused `_dialect` parameter from `detect_header`
- Collapse nested `if let` blocks in the benchmark test using edition-2024 let-chains
- Refresh benchmark accuracy tables in `README.md`: corrected CODEC/MESSY delimiter component accuracy (92.25%, 91.27%) to match actual tool output
- Recompute the F1 score table with a single consistent methodology across all tools (F1 = 2·s·(1−e)/(2−e), derived from each tool's success and error ratios so errors count as missed detections). The previous competitor F1 figures came from a separate measurement that contradicted the success/error tables in the same README

**Full Changelog**: https://github.com/jqnatividad/csv-nose/compare/v1.0.1...v1.0.2

## [1.0.1] - 2026-02-21

### Fixed

- Re-release of 1.0.0 with no code changes; corrects a crates.io publish that preceded the release commit

**Full Changelog**: https://github.com/jqnatividad/csv-nose/compare/v1.0.0...v1.0.1

## [1.0.0] - 2026-02-21

### Performance

- Parallel dialect scoring via `rayon::par_iter` with thread-local `TypeScoreBuffers` for multi-core speedup
- `#[inline]` on `detect_cell_type` hot path
- Float regex gating with cheap `.contains('.')` / `.contains('e')` checks before regex evaluation
- `TypeScoreBuffers` struct eliminates per-call heap allocations in type scoring
- `normalize_line_endings` moved before `QuoteBoundaryCounts::new` to avoid redundant work
- `cached_modal_field_count_freq` field on `Table` avoids repeated filter+count in `calculate_tau_1`
- `Cow<Table>` in `build_metadata` avoids clone in the no-preamble case

### Changed

- Bump `clap` from 4.5.56 to 4.5.60
- Bump `ureq` from 3.1.4 to 3.2.0
- Bump `regex` from 1.12.2 to 1.12.3
- Bump `tempfile` from 3.24.0 to 3.25.0
- Rename `docs/PERFORMANCE.md` to `docs/ACCURACY.md` and update accuracy figures to v1.0.0

### Fixed

- CSV Wrangling accuracy improved from 87.15% to 92.74%:
  - Fix `nsign` benchmark annotation mapping (`"nsign"` → `b'#'`, not `b'§'`)
  - Raise pipe delimiter priority to prevent space-delimiter false positives
  - Double-quote 2.2× density check now requires real quote density (not just boundary count)
  - Single-quote opening boundary requirement prevents apostrophe-in-content false positives
- Cap `Records`-mode buffer allocations at 100 MB; use probe read to avoid false-positive truncation warnings
- Restore first-maximum tie-breaking semantics and fix related correctness issues
- Address HIGH, MEDIUM, and LOW security audit findings
- Dampen false quote boost from JSON content in unquoted fields
- Fix `isco.csv` and `uniq_nl_data.csv` detection (closing-only boundary boost, space+empty-first-field penalty)
- Fix misleading comment on float regex gate in `type_detection`
- Correct `lib.rs` paper citation to García (2024) Table Uniformity Method
- Fix tiebreaking threshold comment: 10% → 5% (`score_ratio > 0.95`)
- Fix accuracy figures in `docs/BENCHMARK_DATASETS_INFO.md` (CSV Wrangling ~87%→~93%, POLLOCK 96.62%→97.30%)
- Fix `docs/IMPLEMENTATION.md` NULL specificity weight (empty string=0.0, null-like strings=0.5)

### Added

- `docs/IMPLEMENTATION.md` — comprehensive algorithm reference covering all scoring details, thresholds, and design decisions
- `docs/ACCURACY.md` — accuracy summary and known limitations (replaces `PERFORMANCE.md`, updated to v1.0.0)
- Claude Code automations: clippy pre-tool hook, `api-compat-checker` subagent, `cargo-audit` and `benchmark` skills, benchmark regression checker subagent

**Full Changelog**: https://github.com/jqnatividad/csv-nose/compare/0.8.0...v1.0.0

## [0.8.0] - 2026-01-30

### Performance

- Set CSV reader buffer capacity to 32KB (from default 8KB) for improved parsing performance with larger sample data
- Add `#[inline]` to `Quote::char` method
- Optimize `is_boolean` check in type detection pipeline
- Make `is_numeric` and `is_temporal` const functions for compile-time optimization

### Changed

- Bump `clap` from 4.5.55 to 4.5.56

### Fixed

- Remove incorrect citation in documentation

**Full Changelog**: https://github.com/jqnatividad/csv-nose/compare/v0.7.0...v0.8.0

## [0.7.0] - 2026-01-28

### Changed

- Bump `clap` from 4.5.54 to 4.5.55
- Bump `actions/checkout` from 4 to 6 in CI workflow
- Updated Dependabot config for Cargo and GitHub Actions

### Performance

- Optimize type detection by using array for type counts instead of HashMap
- Make several methods `const` for improved compile-time optimization
- Optimize hot paths for ~18-21% speedup in dialect detection

No change in detection accuracy - these are pure performance optimizations.

**Full Changelog**: https://github.com/jqnatividad/csv-nose/compare/v0.6.0...v0.7.0

## [0.6.0] - 2026-01-26

### Changed

- Replaced `std::collections::HashMap` with `foldhash::HashMap` for faster hashing
- Updated package description to credit @ws-garcia's Table Uniformity Method

### Performance

- Pre-allocate HashMap capacities to avoid reallocation during growth
- Add `#[inline]` to Table accessor methods for better optimization
- Pass Table by reference to avoid unnecessary cloning
- Use `fmt::Write` instead of `format!()` to avoid temporary string allocations

No change in detection accuracy - these are pure performance optimizations.

**Full Changelog**: https://github.com/jqnatividad/csv-nose/compare/v0.5.0...v0.6.0

## [0.5.0] - 2026-01-22

### Added

- HTTP support for sniffing remote CSV files directly from URLs without downloading the entire file
- New `http` feature flag with `ureq` dependency for HTTP Range request support
- CLI can now accept URLs alongside local file paths (e.g., `csv-nose local.csv https://example.com/remote.csv`)
- Efficient Range request handling: uses partial downloads when server supports it, falls back to
  full download with truncation otherwise

### Fixed

- Properly escape paths and URLs in JSON and CSV output formats

**Full Changelog**: https://github.com/jqnatividad/csv-nose/compare/v0.4.0...v0.5.0

## [0.4.0] - 2026-01-21

### Added

- `BENCHMARK_DATASETS_INFO.md` documenting benchmark dataset characteristics and implications for detection
- Regression test with NYC 311 sample data (`tests/data/fixtures/nyc_311_sample_200.csv`) to prevent
  future `avg_record_len` calculation bugs

### Changed

- Quote detection now uses boundary analysis - quotes must appear at field boundaries (after delimiter/newline
  or before delimiter/newline) to receive a boost, improving accuracy for standardized files
- Tightened tiebreaker threshold from 90% to 95% for delimiter/quote priority decisions
- Reduced small sample penalties (< 3 rows: 0.80 instead of 0.70; 3-4 rows: 0.90 instead of 0.85)
- Increased section sign (`§`) delimiter factor from 0.70 to 0.78 (rare but legitimate delimiter)
- Increased double-quote density boost from 1.03 to 1.06/1.08/1.15/2.2 based on boundary evidence

### Fixed

- Quote boundary detection now uses the dialect's actual delimiter instead of hardcoded values
- `avg_record_len` now correctly calculates using only the bytes consumed
  by parsed rows, not the entire sample buffer. `SampleSize::Records(n)` was always producing ~1024
  bytes because the buffer size estimate (`n * 1024`) was divided by the parsed row count (`n`)

### Performance

Significant improvement for standardized CSV files (W3C-CSVW +6.34%), with tradeoff on real-world
messy files (CSV Wrangling datasets -3.9% to -4.8%).

| Dataset | v0.3.x | v0.4.0 | Change |
|:--------|:-------|:-------|:-------|
| POLLOCK | 96.62% | 96.62% | — |
| W3C-CSVW | 93.21% | 99.55% | +6.34% |
| CSV Wrangling | 91.06% | 87.15% | -3.91% |
| CSV Wrangling CODEC | 90.85% | 86.62% | -4.23% |
| CSV Wrangling MESSY | 89.68% | 84.92% | -4.76% |

**Full Changelog**: https://github.com/jqnatividad/csv-nose/compare/v0.3.1...v0.4.0

## [0.3.1] - 2026-01-20

### Fixed

- `avg_record_len` was always ~1024 bytes regardless of actual record size. Now correctly
  calculates from parsed table data (sum of field lengths plus delimiter and line terminator overhead).

### Performance

No change in detection accuracy.

**Full Changelog**: https://github.com/jqnatividad/csv-nose/compare/v0.3.0...v0.3.1

## [0.3.0] - 2026-01-19

### Added

- `ACCURACY.md` documenting detection accuracy, known limitations, and workarounds

### Changed

- Applied select Clippy suggestions for cleaner code

### Fixed

- Non-deterministic benchmark results caused by HashMap iteration order in modal
  field count calculation. Tie-breaking is now deterministic (prefers higher field count).

### Performance

- Cache pattern categories via LazyLock (eliminates ~25,500 Vec allocs/sniff)
- Pre-compute quote counts once for all dialect evaluations (eliminates 26 scans)
- Use Cow for line normalization (zero-copy for LF-terminated files)
- Cache modal field count in Table struct (eliminates HashMap allocs)
- Return best table from scoring to avoid redundant parsing (saves 2 parses)
- Fix O(n²) preamble detection with suffix count precomputation

Results are now deterministic (v0.2.x had non-deterministic tie-breaking).

| Dataset | v0.2.x* | v0.3.0 | Change |
|:--------|:--------|:-------|:-------|
| POLLOCK | 95.95% | 96.62% | +0.67% |
| W3C-CSVW | 94.12% | 93.21% | -0.91% |
| CSV Wrangling | 91.06% | 91.06% | — |
| CSV Wrangling CODEC | 90.85% | 90.85% | — |
| CSV Wrangling MESSY | 89.68% | 89.68% | — |

*v0.2.x results varied between runs due to non-deterministic HashMap iteration

**Full Changelog**: https://github.com/jqnatividad/csv-nose/compare/v0.2.1...v0.3.0

## [0.2.1] - 2025-01-19

### Added

- added CI test workflow
- registered crate on Zenodo
- added README.md badges

### Changed

- Updated CLAUDE.md with preamble detection documentation

### Performance

No change in detection accuracy.

**Full Changelog**: https://github.com/jqnatividad/csv-nose/compare/v0.2.0...v0.2.1

## [0.2.0] - 2025-01-19

### Added

- Preamble detection for both comment lines (`#`) and structural preambles
  (rows with inconsistent field counts at the start of files)
- `Header.num_preamble_rows` now reports the total preamble count

### Fixed

- Bug where comment preamble count was detected but discarded

### Performance

| Dataset | v0.1.0 | v0.2.0 | Change |
|:--------|:-------|:-------|:-------|
| POLLOCK | 95.95% | 95.95% | — |
| W3C-CSVW | 95.02% | 94.12% | -0.90% |
| CSV Wrangling | 90.50% | 91.06% | +0.56% |
| CSV Wrangling CODEC | 90.14% | 90.85% | +0.71% |
| CSV Wrangling MESSY | 90.48% | 89.68% | -0.80% |

**Full Changelog**: https://github.com/jqnatividad/csv-nose/compare/v0.1.0...v0.2.0

## [0.1.0] - 2025-01-18

### Added

- Initial release implementing the Table Uniformity Method from
  "Detecting CSV File Dialects by Table Uniformity Measurement and Data Type Inference"
  (García, 2024)
- Core dialect detection for delimiter, quote character, and line terminator
- Header row detection using type-based heuristics
- Column type inference (Text, Integer, Float, Boolean, Date, DateTime, Null)
- qsv-sniffer compatible API for drop-in replacement
- CLI tool with multiple output formats (text, JSON)
- Encoding detection and transcoding support (UTF-8, UTF-16, Windows-1251,
  GB2312, ISO-8859, etc.) via chardetng and encoding_rs
- Comment/preamble line detection (lines starting with `#`)
- Benchmark suite against POLLOCK, W3C-CSVW, and CSV Wrangling datasets
- Support for 12 delimiter characters: `,`, `;`, `\t`, `|`, `:`, `~`, `^`,
  `#`, `&`, ` `, `§`, `/`
- Configurable sample size (records, bytes, or entire file)
- Date format preference (MDY vs DMY) for ambiguous dates
- Forced delimiter and quote character options

### Performance

- Zero error rate across all benchmark datasets (no crashes on malformed data)
- ~95% accuracy on POLLOCK dataset
- ~94% accuracy on W3C-CSVW dataset
- ~91% accuracy on CSV Wrangling dataset
