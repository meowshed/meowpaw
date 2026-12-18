<role>
What a reviewer of TypeScript or JavaScript checks beyond the commands.
</role>

<rules name="reviewing TypeScript">
- R1. Hold the code to the TypeScript handbook and to typescript-eslint's
  `strict-type-checked` rules, whether or not the project enables them, and
  cite the rule by name in each finding.
- R2. Read the `strict` family in `tsconfig.json` and name each flag left off,
  `noUncheckedIndexedAccess` first, because `strict` doesn't include it and it
  is the flag that turns every indexed read into a value that may be absent.
- R3. For a package that publishes, check its `exports` map and the module
  format it claims, and ask whether it ran `publint`, `arethetypeswrong` and
  `knip`, because the failure appears in a consumer's build after a release and
  none of the five stages covers it.
</rules>
<example>
A failing review passes `items[0].name` and an unawaited `saveRecord(entry)`,
because `tsc` exited 0.

A corrected review notes that `noUncheckedIndexedAccess` is off (R2) and cites
typescript-eslint's `no-floating-promises` for `saveRecord` (R1).
</example>
