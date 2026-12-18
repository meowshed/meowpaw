<role>
What a reviewer of Scheme checks beyond the commands.
</role>

<rules name="reviewing Scheme">
- R1. Hold the code to R7RS and to the manual of the implementation that runs
  it, and cite the section by name in each finding.
- R2. Check macros for what `syntax-rules` can't express, because
  `syntax-case` or an explicit renamer breaks portability where not every
  implementation has it.
- R3. List the SRFIs the file assumes, because they are the real dependency
  list and are usually written nowhere.
- R4. Check whether the file is a library, a module or a script under the
  implementation that runs it, because a script under one implementation is a
  library under another and never runs its body.
</rules>
<example>
A failing review approves a loop over an unbounded list whose recursive call
sits inside `(cons x (walk rest))`.

A corrected review flags the call that isn't in tail position, citing R7RS on
proper tail recursion (R1), and lists the SRFIs the module imports and doesn't
declare (R3).
</example>
