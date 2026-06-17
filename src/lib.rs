//! Shared inputs for the `regex` vs `regex-lite` benchmark.
//!
//! The replace plugin (crates/rolldown_plugin_replace) builds the fast-path matcher as
//!   `\b(KEY1|KEY2|...)\b`
//! with each KEY `regex::escape`d, then scans the whole source via `captures_iter`.
//! That is the single most regex-heavy user path and the one where `regex`'s
//! aho-corasick / memchr prefilter (dropped by `regex-lite`'s no-SIMD PikeVM) matters most.
//!
//! This crate exposes the corpus generators and patterns; the Criterion harness in
//! `benches/regex_lite.rs` drives the actual measurements.

/// ~1 KB realistic JS chunk that CONTAINS the replace keys.
pub const CHUNK_WITH_KEYS: &str = r#"
function render(state) {
  if (process.env.NODE_ENV !== 'production') {
    console.log('[debug]', state);
  }
  const v = __VERSION__;
  const mode = import.meta.env.MODE;
  return { v, mode, ok: true, items: state.items.map((x) => x * 2) };
}
class Widget {
  constructor(opts) { this.opts = opts; this.count = 0; }
  increment() { this.count += 1; return this.count; }
  toString() { return `Widget(${this.count})`; }
}
export const helpers = {
  clamp: (n, lo, hi) => Math.min(Math.max(n, lo), hi),
  sum: (arr) => arr.reduce((a, b) => a + b, 0),
  pick: (obj, keys) => keys.reduce((o, k) => ((o[k] = obj[k]), o), {}),
};
"#;

/// Same shape, byte-for-byte similar length, but with NO replace keys present.
pub const CHUNK_NO_KEYS: &str = r#"
function render(state) {
  if (someRuntimeFlag !== 'production') {
    console.log('[debug]', state);
  }
  const v = localVersionValue;
  const mode = currentRuntimeMode;
  return { v, mode, ok: true, items: state.items.map((x) => x * 2) };
}
class Widget {
  constructor(opts) { this.opts = opts; this.count = 0; }
  increment() { this.count += 1; return this.count; }
  toString() { return `Widget(${this.count})`; }
}
export const helpers = {
  clamp: (n, lo, hi) => Math.min(Math.max(n, lo), hi),
  sum: (arr) => arr.reduce((a, b) => a + b, 0),
  pick: (obj, keys) => keys.reduce((o, k) => ((o[k] = obj[k]), o), {}),
};
"#;

/// Replace keys, exactly the kind a Vite/define user supplies. The plugin `regex::escape`s
/// each one; we pre-escape here (only `.` needs escaping in these).
pub const KEYS_ESCAPED: &[&str] =
  &[r"process\.env\.NODE_ENV", r"__VERSION__", r"import\.meta\.env\.MODE"];

/// Representative module ids for the include/exclude filter path.
pub const MODULE_IDS: &[&str] = &[
  "src/components/widgets/data-table/index.ts",
  "node_modules/lodash-es/debounce.js",
  "src/utils/math.spec.ts",
  "packages/core/src/runtime/scheduler/microtask.ts",
];

/// The include/exclude filter pattern (`is_match` on a short module id).
pub const FILTER_PATTERN: &str = r"node_modules|\.(spec|test)\.(js|ts|jsx|tsx)$";

/// File sizes the replace scan is measured at, paired with a human label.
pub const SIZES: &[(usize, &str)] =
  &[(4 * 1024, "4KB"), (64 * 1024, "64KB"), (512 * 1024, "512KB"), (2 * 1024 * 1024, "2MB")];

/// Build a `target_bytes`-sized source by repeating one of the JS chunks.
pub fn build_code(target_bytes: usize, with_keys: bool) -> String {
  let chunk = if with_keys { CHUNK_WITH_KEYS } else { CHUNK_NO_KEYS };
  let mut s = String::with_capacity(target_bytes + chunk.len());
  while s.len() < target_bytes {
    s.push_str(chunk);
  }
  s
}

/// The replace fast-path matcher: `\b(KEY1|KEY2|...)\b`.
pub fn replace_pattern() -> String {
  format!(r"\b({})\b", KEYS_ESCAPED.join("|"))
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn build_code_reaches_target() {
    let code = build_code(4 * 1024, true);
    assert!(code.len() >= 4 * 1024);
  }

  #[test]
  fn engines_agree_on_match_count() {
    let pattern = replace_pattern();
    let re = regex::Regex::new(&pattern).unwrap();
    let rl = regex_lite::Regex::new(&pattern).unwrap();
    let code = build_code(64 * 1024, true);
    assert_eq!(re.captures_iter(&code).count(), rl.captures_iter(&code).count());
    assert!(re.captures_iter(&code).count() > 0);
  }
}
