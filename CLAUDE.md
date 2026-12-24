# CLAUDE.md

This repo holds two benchmark suites:

- **Static analyzers and code modifiers** - PHPStan / Mago / ECS / PHP-CS-Fixer / Rector on Laravel `src/` (`setup.sh` + `bench.sh`, `configs/`, `results/`).
- **PHP parsing** - raw parser speed on 3 big corpora: Symfony, Magento, Moodle (per-parser subproject dirs + `benchmark.yaml`).

## Result tables (static analyzers and code modifiers)

In the result tables (README.md and `results/results.md`), bold any `Cold (s)` or `Hot (s)`
value under 2 seconds, e.g. `**1.07**`. Values of 2s or more stay plain.

Cacheless tools (Mago, ECS - always run with `--blink`) keep no cache, so cold == hot. Show one value in the
`Cold (s)` cell and leave the `Hot (s)` cell blank.

## PHP parser benchmarks

Each subproject parses the same corpus and reports timing.

### Layout

- `rector-php-parser-in-go/` - Go, `rectorphp/php-parser-in-go` v0.1.0 (z7zmey lineage re-extracted; new API `parser.Parse([]byte, conf.Config{Version})` + `dumper.NewDumper(w).Dump(node)`).
- `rector-php-parser-in-rust/` - Rust, `rectorphp/php-parser-in-rust` as a git dependency pinned to a commit (no tagged release). Modes `parallel|single|dump`, same shape as `mago-syntax/`.
- `php-parser-in-blood/` - Blood, `TomasVotruba/php-parser-in-blood`, pinned to a commit in its `Makefile` (no tagged release). `make build` clones it and builds with thin LTO + PGO (`tools/build-release.sh`); needs Blood (`BLOOD_VERSION` in CI) and Clang 16+ with `llvm-profdata`. `run` uses its `bench <dir>` mode (parallel); the single-core row is the same mode under `taskset -c 0`. Dump is `php_parser <file>`.

### How a benchmark works

- Corpus = one of `symfony` (+ vendor), `magento` (+ no-dev vendor), `moodle` (bundled libs, no Composer), cloned into `./corpus` by `scripts/clone-corpus.sh <project>`. It is gitignored - every CI job clones it.
- The script also prunes test dirs (`tests`, `Tests`, `Test`, `fixtures`, `Fixtures`) - they hold intentionally-broken PHP fixtures that hard-crash some parsers. Clone and prune live only there.
- Each subproject's `Makefile` has a `run` target wrapping the parse in `time`, pointed at `../corpus`.

### Gotchas

- Built Go binaries and `vendor/` are gitignored.

### CI

`.github/workflows/benchmark.yaml`: push to `main`, pull requests, cron every 12h.

- One job per parser, matrix over `project: [symfony, magento, moodle]`. Each runs `make run` **5 times** per mode, averages the wall-clock ms, measures peak RSS (via `/usr/bin/time -v` on a single direct binary run - wrapping the binary, not `make`), and uploads it as a `duration-<parser>-<project>` artifact (`single|multi-<parser>-<project>.txt`, `Label|ms|mem_mb` format).
- One `dump-*` job per parser parses the single fixture `sample-class.php` (repo root) via `make dump` and prints the node tree to `$GITHUB_STEP_SUMMARY`. These need no corpus (no clone/prune) - just build the tool. Each `make dump` target calls the parser's dump entrypoint: rector-go takes a `-dump <file>` flag; mago uses a `dump <file>` mode arg (prints `{program:#?}`); blood takes the file as its only arg.
- The `summary-*` jobs download all artifacts, collect them with `find` (not a glob - files may be nested per artifact), and render one fixed-width table (`column -t`) per project into `$GITHUB_STEP_SUMMARY` (also `tee`'d to the job log).
- `nikic/php-parser` is no longer run (too slow on big corpora); README keeps its last Laravel number as a static note.

### Editing the timing table

Keep the artifact line format `Label|ms|mem_mb`. The summary sorts numerically on the second `|`-field (ms) and renders `mem_mb` as the "Peak mem" column, so the label must not contain `|`.
