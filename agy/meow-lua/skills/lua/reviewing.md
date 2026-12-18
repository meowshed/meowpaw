<role>
What a reviewer of Lua or of a Neovim plugin checks beyond the commands.
</role>

<rules name="reviewing Lua">
- R1. Hold the code to the reference manual of the Lua runtime the host names,
  and a Neovim plugin to Neovim's `:help lua-guide` and `:help lua-plugin`,
  and cite the section by name in each finding.
- R2. Check that a Neovim plugin's `setup()` merges the user's options into
  the defaults and replaces none, because a replaced table drops every default
  the user didn't restate.
- R3. Check what each `pcall` returns and what the error object is, because
  anything may be thrown and a caller assuming a string mishandles a table.
- R4. Check that each autocommand sits in a group cleared on reload, because
  a reload otherwise registers it twice.
- R5. Check a buffer or window handle's validity before use, and the fast
  event context before calling the API, with `vim.schedule` where needed,
  because a handle can close between the event and the call.
- R6. Prefer `vim.system` over `jobstart`, because `vim.system` is the API
  Neovim now documents for running a process.
- R7. Report a Neovim plugin that assumes it loads as a start plugin, because
  the built-in manager, `vim.pack`, loads plugins as opt.
</rules>
<example>
A failing review passes a helper that assigns `count = 0` without `local` and
a `plugin/` file that requires the whole module at startup, because the
linter reported nothing.

A corrected review flags the global the missing `local` creates, citing the
reference manual's section on variables, and the startup cost, citing `:help
lua-plugin` on lazy loading (R1).
</example>
