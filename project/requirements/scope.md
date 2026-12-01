---
artifact: requirements
topic: scope
revised: 2026-12-01
---

# What the harness supports

## REQ-2330

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1110

The harness MUST declare the set of languages and tools it supports.

Support is then a claim someone can falsify, not an impression the catalogue gives.

## REQ-2332

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1190, SPC-1310

The harness MUST resolve the five verification verbs for Rust, detected from Cargo.

## REQ-2334

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1190, SPC-1340

The harness MUST resolve the five verification verbs for Go, detected from a Go module.

## REQ-2336

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1190, SPC-1330

The harness MUST resolve the five verification verbs for Python, detected from a Python project.

## REQ-2338

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1190, SPC-1320

The harness MUST resolve the five verification verbs for TypeScript and JavaScript, detected from a Node package.

## REQ-2340

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1190, SPC-1360

The harness MUST resolve the five verification verbs for C#, detected from a .NET solution or project.

## REQ-2342

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1190, SPC-1370

The harness MUST resolve the five verification verbs for Lua, detected from a Lua rockspec or language-server configuration.

## REQ-2344

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1190, SPC-1370

The harness MUST resolve the five verification verbs for Neovim plugins, detected from a Lua plugin laid out for Neovim.

## REQ-2346

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1190, SPC-1380

The harness MUST resolve the five verification verbs for Godot and GDScript, detected from a Godot project.

## REQ-2348

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1190, SPC-1385

The harness MUST resolve the five verification verbs for Starlark, detected from a Bazel or Buck workspace.

## REQ-2350

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1190, SPC-1390

The harness MUST resolve the five verification verbs for Scheme, detected from a Scheme project.

## REQ-2352

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1195

The harness MUST resolve the five verification verbs for Markdown, detected from a corpus of Markdown.

## REQ-2354

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1140

The harness MUST be able to work with a task runner the repository declares, invoking work through the tasks it declares and not the commands beneath them.

## REQ-2356

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- imposed: kept through the reset of ADR-4950

The harness MUST be able to work with the version control system in use, using its own commands and not assuming the default one.

## REQ-2358

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST be able to work with the code host the repository uses, creating, linking and reading back the work items the record projects onto.

## REQ-2360

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST be able to work with the tracker the repository declares, projecting the record onto it as a mapping and not as an integration.

## REQ-2362

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- imposed: kept through the reset of ADR-4950

The harness MUST be able to work with a repository packer, packing the repository for a model without reading its secret material.

## REQ-2364

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1060

The harness MUST be able to work with a worktree manager, working on several branches at once without switching one checkout.

## REQ-2366

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- imposed: kept through the reset of ADR-4950

The harness MUST be able to work with a document query tool, querying the corpus without loading it.
