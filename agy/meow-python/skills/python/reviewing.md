<role>
What a reviewer of Python checks beyond the commands.
</role>

<rules name="reviewing Python">
- R1. Hold the code to PEP 8, PEP 484, the typing documentation and the
  Python tutorial's warnings, and cite the source by name in each finding.
- R2. Ask whether the typing is checked or decorative, because annotations no
  configured checker reads look like a typed codebase and are comments.
- R3. Check the scope of each pytest fixture and whether `pytest-randomly` is
  installed, because a wrongly scoped fixture makes tests pass in one order and
  fail in another.
- R4. Ask whether the package imports from a clean environment, because
  packaging defects live there and no test in the repository looks.
- R5. Note when `deptry` or `vulture` isn't configured, and say nothing checks
  for a dependency declared and unused, or used and undeclared, or for
  definitions nothing references.
</rules>
<example>
A failing review passes `def collect(item, seen=[]):` and a bare `except:`,
because the tests passed.

A corrected review cites the Python tutorial's warning on mutable default
arguments and PEP 8's rule on bare `except:` clauses (R1).
</example>
