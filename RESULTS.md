# `regex` vs `regex-lite` benchmark

Raw comparison of the two engines on the rolldown replace-plugin fast path and the
`include`/`exclude` filter path.

## Setup

- Pattern (replace fast path): `\b(process\.env\.NODE_ENV|__VERSION__|import\.meta\.env\.MODE)\b`
  scanned via `captures_iter` over module source.
- Build: `cargo bench` (`[profile.bench]`: `opt-level = 3`, `lto = "fat"`, `codegen-units = 1`).
- `regex 1.12.4` vs `regex-lite 0.1.9` (versions pinned by the workspace).
- Machine: Windows 11 dev box. Numbers are Criterion medians and are ballpark; the **ratios**
  are stable across runs (the sub-100 ns filter path is the noisiest).
- Reproduce: `cd regex-lite-bench && cargo bench` (Criterion harness in `benches/regex_lite.rs`).

## Replace scan — WITH keys (realistic, ~6 matches/KB)

| file size | regex µs/iter | regex-lite µs/iter | slowdown | regex throughput | regex-lite throughput |
|-----------|--------------:|-------------------:|---------:|-----------------:|----------------------:|
| 4 KB      |           1.7 |              182.4 |  **105×** |       2.35 GiB/s |               23 MiB/s |
| 64 KB     |          29.0 |             2350.4 |   **81×** |       2.11 GiB/s |               27 MiB/s |
| 512 KB    |         229.7 |            19055.0 |   **83×** |       2.13 GiB/s |               26 MiB/s |
| 2 MB      |         835.7 |            74759.0 |   **90×** |       2.34 GiB/s |               27 MiB/s |

## Replace scan — NO keys (0 matches; the common case)

| file size | regex µs/iter | regex-lite µs/iter | slowdown | regex throughput | regex-lite throughput |
|-----------|--------------:|-------------------:|---------:|-----------------:|----------------------:|
| 4 KB      |          0.43 |              132.6 |  **306×** |       9.42 GiB/s |               32 MiB/s |
| 64 KB     |           5.2 |             2689.3 |  **514×** |       11.7 GiB/s |               23 MiB/s |
| 512 KB    |          38.4 |            19904.0 |  **518×** |       12.7 GiB/s |               25 MiB/s |
| 2 MB      |         152.7 |            76448.0 |  **501×** |       12.8 GiB/s |               26 MiB/s |

## include/exclude filter — `is_match` on a module id (short string)

Pattern `node_modules|\.(spec|test)\.(js|ts|jsx|tsx)$`, 4 representative ids:

| engine     | per id |
|------------|-------:|
| regex      |   54 ns |
| regex-lite | 1034 ns |
| slowdown   |  **19×** |
