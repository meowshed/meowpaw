<role>
What a reviewer of GDScript and Godot scenes checks beyond the commands.
</role>

<rules name="reviewing GDScript and scenes">
- R1. Hold the code to the GDScript style guide and the best-practice pages of
  the Godot documentation for the engine version, thread safety included, and
  cite the page by name in each finding.
- R2. Read a `.tscn` change as a diff, because a node reparented is visible
  there and nowhere else.
- R3. Look for a second toolchain under a GDExtension, because a C++ build
  sits beneath the project and no Godot command reports it.
</rules>
<example>
A failing review passes a worker thread calling `add_child(node)` directly,
because `gdlint` reported zero warnings.

A corrected review reports the scene tree changed from another thread and
asks for `call_deferred`, citing the documentation's page on thread-safe APIs
(R1).
</example>
