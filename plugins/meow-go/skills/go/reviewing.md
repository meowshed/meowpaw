<role>
What a reviewer of Go checks beyond the commands.
</role>

<rules name="reviewing Go">
- R1. Hold the code to Effective Go and Go Code Review Comments, and cite the
  section by name in each finding.
- R2. Check that a long operation takes a context and stops when it is
  cancelled, because no stage asks whether it can be cancelled at all.
- R3. Check that the code uses no standard-library function newer than the
  `go` line declares, because a consumer on the declared version fails to
  build where the author's newer toolchain didn't.
</rules>
<example>
A failing review approves `fmt.Errorf("load config: %v", err)` where callers
check `errors.Is(err, os.ErrNotExist)`, because `go vet` was clean.

A corrected review asks for `%w`, citing the error-wrapping guidance in Go Code
Review Comments (R1), and flags a call to `slices.Concat` in a module whose
`go` line says 1.21 (R3).
</example>
