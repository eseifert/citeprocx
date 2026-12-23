# Security policy

citeprocx is meant to handle styles, locales, reference data and citation affixes from untrusted sources. If such input can do harm, please report it.

## Reporting a vulnerability

Please use [private vulnerability reporting](https://github.com/eseifert/citeprocx/security/advisories/new) on GitHub, not a public issue. Helpful are the version or commit, the input that causes the problem, and what happens. The smaller the input, the better.

## What counts as a vulnerability

- a panic, a stack overflow or an endless loop caused by input
- memory use or running time that the limits in `Limits` do not bound
- text from input that reaches the HTML output without being escaped
- a memory error of any kind

Wrong citations are ordinary bugs. Please open a public issue for them.

## Supported versions

Fixes go to the latest minor version, and into a new patch release of it.
