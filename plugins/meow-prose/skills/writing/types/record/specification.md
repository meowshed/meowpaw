<role>
A specification says what the system does now, part by part. It is living, so
it states the present with no history phrases, and declares `states:` in its
front matter.
</role>

<rules name="sections, in order">
1. Scope: What the part covers and what it leaves to other specifications.
2. Boundary: The surfaces the part exposes, in a table.
3. Behaviour: What it does, each statement tracing to a requirement in force,
   with a `### Not built yet` subsection listing any approved requirement not
   yet built.
4. Failure paths: Each condition and what happens, in a table.
5. Questions: Seven fixed subsections answering what the part is for, what it
   depends on, what depends on it, where its data lives, what crosses a trust
   boundary, how it fails and how it is deployed (or `unanswered` where not yet
   known).
</rules>

<rules name="done">
It is done when every statement traces to a requirement, every requirement in
force appears in some specification, and all seven questions are present.
</rules>
