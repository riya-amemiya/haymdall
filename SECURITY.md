# Security Policy

## Supported versions

The latest version of `haymdall` on crates.io receives security updates.

## Reporting a vulnerability

Do not open a public GitHub issue for a security problem.

Report it through GitHub private vulnerability reporting:

https://github.com/riya-amemiya/haymdall/security/advisories/new

If that form is unavailable, email riya-amemiya+github@tokidux.com.

Include a description of the issue, steps to reproduce, affected versions, and
a proof of concept when you have one.

Please wait for a maintainer response before any public disclosure.

## What to report

Report defects in this crate, including a read outside of the haystack or the
needle, an AVX2 instruction on a processor without AVX2, a place that a search
misses or invents, a panic, and time that grows out of proportion on a crafted
needle or haystack. `src/x86.rs` holds the only `unsafe` block of the crate,
which chooses between the AVX2 and the SSE2 searches.
