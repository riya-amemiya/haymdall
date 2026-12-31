# AI Assistant Guide for haymdall

## Project Overview

`haymdall` is a Rust library that finds bytes and substrings: the first or the
last place of one, two, or three bytes, the count of a byte, and the places of
a needle.

| Path | Contents |
| --- | --- |
| `src/lib.rs` | `memchr`, `memchr2`, `memchr3`, `memrchr`, `count`, and `frequency` |
| `src/memmem.rs`, `src/memmem/portable.rs` | `Finder`, `TwoWay`, and the substring searches outside x86_64 |
| `src/x86.rs` | The AVX2 and the SSE2 searches, and the choice between them at run time |
| `src/portable.rs` | The byte searches outside x86_64 |
| `src/tests.rs` | The unit tests |
| `benches/compare.rs` | The times next to those of memchr |
| `fuzz/` | The fuzz target `compare`, a workspace of its own |

Read [`docs/architecture.md`](docs/architecture.md) before changing a search or
a threshold, and update it in the same change. Read
[`docs/claude/ci.md`](docs/claude/ci.md) before changing a workflow, Dependabot,
or the Mergify rules, or when a CI job fails.

## Commands

```sh
cargo test
cargo +nightly fmt
cargo +nightly clippy --all-targets -- -D warnings
cargo bench --bench compare
cargo +nightly fuzz run compare -- -runs=100000
```

## Code Conventions

- The macro `pick!` in `src/x86.rs` holds the only `unsafe` block of the crate.
  It calls an AVX2 search only after the test for AVX2. A second `unsafe` block
  needs the approval of the maintainer.
- The crate calls no C code and has no dependency. `memchr` is a dev-dependency
  for the benchmark. A new dependency needs the approval of the maintainer and
  an exact version when it is a dev-dependency.
- A new search for x86_64 goes into the macro `searches!`, so that the AVX2 and
  the SSE2 module both get it, and its test into the list of
  `a_processor_without_avx2_gives_the_same_results`. Every other target takes
  the search from `src/portable.rs` or `src/memmem/portable.rs`.
- The search of a crafted needle in a crafted haystack stays linear in the
  haystack.
- Every public item has a doc comment that says what it returns and when it
  panics, and the README is the documentation of the crate. Source files carry
  no other comments. Add one only when the maintainer asks for it.
- Clippy pedantic passes with `-D warnings`. The lints that are off stand in
  `[lints.clippy]` of `Cargo.toml`, and no file adds an `#[allow]`.
- Code, tests, commits, and documentation are in English. Characters outside
  ASCII in tests are written as escapes.
- A test checks one behavior and is named as a sentence.

## Pull Requests

- Commit messages and pull request titles follow Conventional Commits and are a
  single line.
- Put `!` before the colon of the title of a pull request that breaks the public
  API on purpose, such as `feat!: ...`. Without it the job `semver` fails.
- Open a pull request as soon as the change is written, formatted, and linted.
  CI runs the tests, the fuzzing, and CodeQL.
- Put the `benchmark` label on a pull request that changes a search, and compare
  the head with the base on every target. No search gets slower.
- Describe a change by what it does for this crate. No file, commit, or pull
  request names a project that depends on the crate.
- Only the maintainer pushes a version tag, because the tag publishes the crate.
