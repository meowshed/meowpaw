<role>
What a reviewer of Starlark checks beyond the commands.
</role>

<rules name="reviewing Starlark">
- R1. Hold the code to the Starlark language specification and to the build
  system's documentation on macros and rules, and cite the section by name in
  each finding.
- R2. Check each `load()` and each builtin against the build system that
  evaluates the file, because resolution and builtins differ between hosts, so
  a snippet that formats cleanly can fail there.
</rules>
<example>
A failing review approves a `.bzl` module that appends to a top-level list
inside a rule implementation, because `buildifier` reported nothing.

A corrected review flags the mutation of a frozen module-level value, citing
the specification's section on freezing (R1).
</example>
