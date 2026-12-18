<role>
What a reviewer of C# checks beyond the commands.
</role>

<rules name="reviewing C#">
- R1. Hold the code to the .NET Framework Design Guidelines and to the .NET
  guidance on `async` and on `Dispose`, and cite the guideline or the analyser
  rule by name in each finding.
- R2. Report `<LangVersion>preview</LangVersion>` or
  `EnablePreviewFeatures`, because the repository then depends on something
  that can change under it.
- R3. Report a solution still in the `.sln` format as one `dotnet sln migrate`
  would make reviewable, and never migrate it, because the choice is the
  repository's.
</rules>
<example>
A failing review passes a library method that blocks with `.Result`, because
the build stayed green.

A corrected review cites the .NET async guidance and analyser rule CA2007 for
the blocking call and the missing `ConfigureAwait(false)` at the library
boundary (R1).
</example>
