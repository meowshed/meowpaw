<role>
What a reviewer of Rust checks beyond the commands.
</role>

<rules name="reviewing Rust">
- R1. Hold the code to the Rust API Guidelines, the Rust Style Guide and the
  descriptions of clippy's lints, whether or not the policy enables them, and
  cite the guideline or the lint by name in each finding.
- R2. Flag each `unwrap` and `expect` outside a test, except in the startup
  code of `main` and an `expect` that follows a check establishing the
  invariant its message names, because those two are accepted practice and a
  finding there is one nobody fixes.
- R3. Ask which feature combinations nothing builds, because the stages build
  the default set or all features, and a consumer enabling two of them gets
  code no run has covered.
</rules>
<example>
A failing review passes a library function calling `.unwrap()` on a parsed
argument and an `unsafe` block with no comment, because `cargo clippy` was
clean under the default groups.

A corrected review flags the `.unwrap()` on input (R2) and cites clippy's
`undocumented_unsafe_blocks` for the missing `// SAFETY:` comment (R1).
</example>
