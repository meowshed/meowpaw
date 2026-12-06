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
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190, SPC-1310

The harness MUST resolve the five verification stages for Rust, detected from Cargo.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2334

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190, SPC-1340

The harness MUST resolve the five verification stages for Go, detected from a Go module.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2336

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190, SPC-1330

The harness MUST resolve the five verification stages for Python, detected from a Python project.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2338

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190, SPC-1320

The harness MUST resolve the five verification stages for TypeScript and JavaScript, detected from a Node package.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2340

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190, SPC-1360

The harness MUST resolve the five verification stages for C#, detected from a .NET solution or project.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2342

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190, SPC-1370

The harness MUST resolve the five verification stages for Lua, detected from a Lua rockspec or language-server configuration.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2344

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190, SPC-1370

The harness MUST resolve the five verification stages for Neovim plugins, detected from a Lua plugin laid out for Neovim.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2346

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190, SPC-1380

The harness MUST resolve the five verification stages for Godot and GDScript, detected from a Godot project.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2348

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190, SPC-1385

The harness MUST resolve the five verification stages for Starlark, detected from a Bazel or Buck workspace.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2350

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1190, SPC-1390

The harness MUST resolve the five verification stages for Scheme, detected from a Scheme project.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2352

- class: functional
- status: approved
- revised: 2026-12-06
- verification: behavioural
- elaborates: SPC-1195

The harness MUST resolve the five verification stages for Markdown, detected from a corpus of Markdown.

Amended by ADR-4990: says "stage", the term REQ-4200 requires, for "verb".

## REQ-2358

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1080

The harness MUST be able to work with the code host the repository uses, creating, linking and reading back the work items the record projects onto.

## REQ-2362

- class: functional
- status: approved
- revised: 2026-12-01
- verification: behavioural
- elaborates: SPC-1130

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
- elaborates: SPC-1130

The harness MUST be able to work with a document query tool, querying the corpus without loading it.
