---
id: index
artifact: index
status: live
revised: 2026-12-01
---

# Requirements

The requirements of one topic sit in one file, `<topic>.md`, each a section
headed by its identifier with its fields as a list, so related obligations read
together and each still resolves, freezes and is cited on its own (SPC-1070).
Each names its ground: the specification it elaborates, or who imposed it.
`paw index requirement --write` generates everything below from the tree, and
`paw check index` reports it when it falls out of date.

<!-- meow-flow index -->

1170 requirements in all: 1170 approved.

## adoption

- [REQ-0010](adoption.md#req-0010): The harness MUST be installable into an existing repository without changing that repository's build, its dependencies or its directory layout beyond adding files the harness owns.
- [REQ-0012](adoption.md#req-0012): A repository MUST be able to adopt any subset of the harness's disciplines.
- [REQ-0014](adoption.md#req-0014): The smallest adoptable subset of the harness MUST work as a harness on its own, not as a fragment that makes sense only with more installed.
- [REQ-0016](adoption.md#req-0016): The harness MUST work in a repository whose language it knows nothing of, losing only the checks that need that knowledge.
- [REQ-0018](adoption.md#req-0018): Every artifact the harness writes MUST be plain text that someone without the harness installed can read and edit, in no format only the harness can parse.
- [REQ-0022](adoption.md#req-0022): A repository MUST be able to override any harness convention.
- [REQ-0024](adoption.md#req-0024): An override MUST be a file in the repository, never an edit to an installed harness file, because an edited installation is lost at the next upgrade.
- [REQ-0026](adoption.md#req-0026): Where a repository already has a convention of its own, whether a template, a command, a configuration or a standard, the harness MUST use it and supply its own only where none exists.
- [REQ-0028](adoption.md#req-0028): Installing the harness MUST NOT oblige a repository to keep the record.
- [REQ-0030](adoption.md#req-0030): A repository that keeps no record MUST still receive routing, the verification stages, the gates, the evidence rules and the source-control conventions.
- [REQ-0032](adoption.md#req-0032): Adoption MUST be complete at each of three levels, each usable without the one above it: the kernel alone, the method with the record kept by hand and the method with the tool that reads the record.
- [REQ-0036](adoption.md#req-0036): Where the harness can't do something because a unit, a tool or an artifact is absent, it MUST report the capability as unavailable.
- [REQ-0038](adoption.md#req-0038): A report of an unavailable capability or an unresolved stage MUST name what would make it available.
- [REQ-0040](adoption.md#req-0040): The harness MUST NOT substitute a weaker capability for an unavailable one.
- [REQ-3178](adoption.md#req-3178): The harness MUST NOT require anything a person installs or operates separately from the units it ships, though a unit may carry a program, a server or a daemon of its own.
- [REQ-3180](adoption.md#req-3180): A unit MUST keep whatever it needs to run its own capabilities inside the unit or in the per-unit directory the platform provides, never in the repository it works on.

## architecture

- [REQ-2250](architecture.md#req-2250): The harness MUST carry an architecture description organised by concern, whose parts are the ones the repository declared for the specification.
- [REQ-2252](architecture.md#req-2252): The architecture description MUST answer a fixed set of questions and show each question it leaves unanswered as unanswered.
- [REQ-2254](architecture.md#req-2254): A design MUST frame every concern it identifies in at least one view, and report each concern no view frames.
- [REQ-2256](architecture.md#req-2256): A description or a diagram MUST stay at one abstraction level and name it.
- [REQ-2258](architecture.md#req-2258): The architecture description MUST state the dependencies permitted between parts.
- [REQ-2260](architecture.md#req-2260): The harness MUST check every architectural property a program can settle, because a property left to periodic review erodes between reviews.
- [REQ-2262](architecture.md#req-2262): The harness MUST assess every architectural property a program can't settle, as a declared judgement.
- [REQ-2264](architecture.md#req-2264): The harness MUST NOT report a passing set of checks on individual properties as an architectural pass, because a system can satisfy every one and fail in combination.
- [REQ-2266](architecture.md#req-2266): The implement step MUST be given the parts its work touches and the dependencies it may use, so it doesn't infer the structure from the file tree.
- [REQ-2268](architecture.md#req-2268): The review step MUST be given the parts a change touches and the dependencies it adds, because a structural regression doesn't show in a diff.

## artifacts

- [REQ-0510](artifacts.md#req-0510): Where the repository declares no location for the record, its artifacts MUST live in the repository under version control.
- [REQ-0514](artifacts.md#req-0514): Each artifact MUST carry machine-readable metadata, in the document itself, declaring its kind, its status and the date it was last revised.
- [REQ-0516](artifacts.md#req-0516): The harness MUST fix the meaning of each artifact kind.
- [REQ-0518](artifacts.md#req-0518): The harness MUST identify an artifact by its declared path and its own metadata, and never by its file name.
- [REQ-0519](artifacts.md#req-0519): The record's layout MUST divide artifacts by kind, and never by the unit of work that produced them.
- [REQ-0520](artifacts.md#req-0520): The repository MUST declare the location of each artifact kind.
- [REQ-0521](artifacts.md#req-0521): The harness MUST read and write the record where the repository declares it lives, in its own tree, in another repository or in a folder at a path relative to its root that may lie outside it, and in its own tree where the repository declares nothing.
- [REQ-0522](artifacts.md#req-0522): Every artifact tree MUST have an index listing what it contains and the status of each entry.
- [REQ-0523](artifacts.md#req-0523): A change that adds, moves or deletes a document MUST update the documentation's index in the same change.
- [REQ-0524](artifacts.md#req-0524): Checking the record MUST report an index entry with no file and a file with no index entry.
- [REQ-0525](artifacts.md#req-0525): The specification's index MUST list a document after everything it cites, so that reading it in order never needs a forward reference.
- [REQ-0526](artifacts.md#req-0526): A template MUST ship with the unit that owns it.
- [REQ-0527](artifacts.md#req-0527): Where the declared location of the record is under no version control, the harness MUST report the record as local to this machine.
- [REQ-0528](artifacts.md#req-0528): A file in the repository MUST be able to override a template, so a project adapts the harness without forking it.
- [REQ-0530](artifacts.md#req-0530): A repository MUST be able to declare project-wide principles that outrank any individual artifact.
- [REQ-0532](artifacts.md#req-0532): Every step MUST read the repository's declared principles before it produces anything.
- [REQ-0534](artifacts.md#req-0534): An artifact MUST open with a section that lets a reader stop, saying what it covers and what it doesn't.
- [REQ-0535](artifacts.md#req-0535): A template section MUST accept an answer stating that there is nothing to say, so that an empty section is stated and never padded.
- [REQ-0540](artifacts.md#req-0540): An artifact that exists in one copy MUST be named and not numbered.
- [REQ-0544](artifacts.md#req-0544): Review MUST NOT produce an artifact in the repository.
- [REQ-0548](artifacts.md#req-0548): An identifier MUST become permanent when something first cites it, so it can be reallocated only while its artifact is a draft that nothing cites.
- [REQ-0550](artifacts.md#req-0550): The harness MUST allocate identifiers in blocks per topic, with gaps, so a later statement joins its neighbours and doesn't land at the end, away from what it belongs with.
- [REQ-0552](artifacts.md#req-0552): A withdrawn statement MUST be collected where it doesn't interrupt the live document.
- [REQ-0554](artifacts.md#req-0554): Superseded material MUST be moved to a named frozen state that says it is historical, or discarded with a recorded reason.
- [REQ-0556](artifacts.md#req-0556): A decision MUST record the alternatives that were available.
- [REQ-0558](artifacts.md#req-0558): A decision MUST record why each alternative lost.
- [REQ-0560](artifacts.md#req-0560): A decision MUST record what would reverse it, as a condition and not as an opinion.
- [REQ-0562](artifacts.md#req-0562): A decision MUST record what it costs.
- [REQ-0564](artifacts.md#req-0564): Where a question admits them, a research record or a decision MUST compare at least three alternatives.
- [REQ-0566](artifacts.md#req-0566): A decision MUST be argued against before it is recorded, with the strongest objection stated in full and not summarised away.
- [REQ-0568](artifacts.md#req-0568): The harness MUST be able to record a generalisable insight apart from decisions, requirements and history.
- [REQ-0569](artifacts.md#req-0569): The title of a recorded insight MUST state its claim, and not its date or its topic, because a list of titles is how an insight is retrieved.
- [REQ-0570](artifacts.md#req-0570): A recorded insight MUST NOT duplicate activity that the version control history holds.
- [REQ-0571](artifacts.md#req-0571): A recorded insight MUST end with the pattern worth carrying, generalised past the case that produced it.
- [REQ-0572](artifacts.md#req-0572): A recorded insight MUST be written only when something was learned, and never because a schedule asks for one.
- [REQ-0573](artifacts.md#req-0573): An artifact's metadata MUST be validated against its kind's schema, a status outside its kind's vocabulary included, before anything relies on it.
- [REQ-0574](artifacts.md#req-0574): A recorded insight MUST carry evidence as a number, a measurement or a reproducible observation.
- [REQ-0575](artifacts.md#req-0575): The harness MUST generate an index from the tree, because an index kept by hand is a second source that drifts.
- [REQ-0576](artifacts.md#req-0576): Where hypotheses were refuted on the way to a conclusion, the record MUST list them with why each looked correct.
- [REQ-0578](artifacts.md#req-0578): Where work predicts a measurable outcome, the prediction MUST be recorded before the work that tests it.
- [REQ-0580](artifacts.md#req-0580): A recorded insight MUST be retrieved on demand, and not loaded into context by default.
- [REQ-0582](artifacts.md#req-0582): A decided status MUST be stored, because it records an act someone took.
- [REQ-0584](artifacts.md#req-0584): An observed status MUST be derived from the tree, and never stored in an artifact's metadata.
- [REQ-0587](artifacts.md#req-0587): Every kind that has decided statuses MUST take them from one vocabulary shared by every such kind, with no word of its own for an act another kind already names.
- [REQ-0588](artifacts.md#req-0588): Each kind of artifact MUST declare the statuses it may carry.
- [REQ-0591](artifacts.md#req-0591): The observed statuses MUST come from one shared vocabulary.
- [REQ-0592](artifacts.md#req-0592): A living document MUST carry the status `live` and no other.
- [REQ-0594](artifacts.md#req-0594): A record at `status: done` MUST stay frozen under the rules that applied when it was approved.
- [REQ-2668](artifacts.md#req-2668): A decision record MUST keep withdrawn, rejected and superseded as three distinct states.
- [REQ-2732](artifacts.md#req-2732): The constitution MUST NOT be the only carrier of a rule that must hold every time, though it may name the check that carries the rule.
- [REQ-2734](artifacts.md#req-2734): The constitution MUST target under about 200 lines.
- [REQ-2736](artifacts.md#req-2736): Every rule in the constitution MUST be specific enough to verify, naming the command, the path or the value and not the intention.
- [REQ-2738](artifacts.md#req-2738): Two rules in the constitution that pull against each other MUST be merged into one rule that states its exception.
- [REQ-2740](artifacts.md#req-2740): Initialisation MUST NOT copy the method into a repository's constitution, which stays a document separate from the harness's, with a different author.
- [REQ-2742](artifacts.md#req-2742): A rule the harness ships MUST NOT depend on being read last, because its constitution is one of several loaded and isn't the last.
- [REQ-2744](artifacts.md#req-2744): The constitution MUST carry only what is always relevant, can't be checked and can't be derived, and so no procedure, language-specific material, explanation of the method or anything the repository already shows.
- [REQ-2746](artifacts.md#req-2746): A rule MUST be removed from the constitution when the failure it prevents stops recurring.
- [REQ-2850](artifacts.md#req-2850): The vision MUST state its quality goals in priority order, with ties broken.
- [REQ-2852](artifacts.md#req-2852): Every claim in the vision MUST be made falsifiable by a requirement, or be removed.
- [REQ-2854](artifacts.md#req-2854): The vision MUST name the risks that are live now.
- [REQ-2856](artifacts.md#req-2856): The vision MUST NOT carry a roadmap or dates, which in a living document are wrong on a schedule.
- [REQ-2857](artifacts.md#req-2857): The vision MUST NOT repeat a requirement.
- [REQ-2858](artifacts.md#req-2858): A specification document MUST state what the part is, what it is made of, how it behaves, and what it offers and requires.
- [REQ-2859](artifacts.md#req-2859): A specification document MUST NOT state why any of it was chosen.
- [REQ-2860](artifacts.md#req-2860): A parent specification document MUST carry what is true of the whole and the contract between its children.
- [REQ-2861](artifacts.md#req-2861): A parent specification document MUST NOT summarise a child.
- [REQ-2862](artifacts.md#req-2862): A specification template MUST leave the order of its sections to the project, because the trace and not the layout makes the specification correct.
- [REQ-2864](artifacts.md#req-2864): A research document MUST carry a method section stating what was read, what was run, what was searched and what couldn't be obtained.
- [REQ-2866](artifacts.md#req-2866): A research document MUST open with what was found and not with what the document is about, because that decides whether it is read.
- [REQ-2868](artifacts.md#req-2868): Every source a research document lists MUST carry the date it was read.
- [REQ-2869](artifacts.md#req-2869): A fact that will change MUST carry its date where it is stated.
- [REQ-2870](artifacts.md#req-2870): An index over a record MUST be ordered by identifier, so a reader arriving with a citation finds it at once.
- [REQ-2871](artifacts.md#req-2871): An index MUST carry a view grouped by topic once its tree holds more than a few dozen entries.
- [REQ-2872](artifacts.md#req-2872): An index row MUST carry what the document concluded, taken from the document's own summary, and not what it is about.
- [REQ-2873](artifacts.md#req-2873): An index row MUST carry only a stored status.
- [REQ-2874](artifacts.md#req-2874): A requirement MUST carry a rationale exactly where its obligation would otherwise look arbitrary, and none where the text already carries its reason.
- [REQ-2876](artifacts.md#req-2876): A requirement MUST name what it rests on: a research record, a specification, or, where it is imposed from outside, what imposed it, such as a person's instruction, apart from the research that noticed it.
- [REQ-2878](artifacts.md#req-2878): A requirement MUST NOT carry a priority, an owner or a difficulty.
- [REQ-2880](artifacts.md#req-2880): The harness MUST check mechanically that a requirement carries one obligation.
- [REQ-2882](artifacts.md#req-2882): A requirement verified by judgement MUST name whether an agent or a person judges it.
- [REQ-2884](artifacts.md#req-2884): A decision MUST record, when it is made, how anyone will know it was realised.
- [REQ-2886](artifacts.md#req-2886): A decision MUST state what it doesn't settle.
- [REQ-2888](artifacts.md#req-2888): A decision's title MUST state the decision and not the topic, so a list of decisions reads as a list of positions.
- [REQ-2890](artifacts.md#req-2890): A draft decision that can't say what the system does after it that it didn't do before MUST be merged with its neighbours, or split by capability and not by component.
- [REQ-2910](artifacts.md#req-2910): A defect record MUST describe one defect, so that it can be closed.
- [REQ-2912](artifacts.md#req-2912): A defect record MUST state both what was expected and what happened.
- [REQ-2914](artifacts.md#req-2914): A defect record MUST give ordered steps from a stated starting state, or say why the defect can't be reproduced and give its frequency.
- [REQ-2916](artifacts.md#req-2916): A defect record MUST state the environment and the versions exactly.
- [REQ-2917](artifacts.md#req-2917): A defect record MUST record the revision it was observed at.
- [REQ-2918](artifacts.md#req-2918): A defect record MUST carry evidence.
- [REQ-2919](artifacts.md#req-2919): Evidence in a defect record MUST be sanitised.
- [REQ-2920](artifacts.md#req-2920): A defect record MUST cite the requirement it violates, or say that none exists.
- [REQ-2922](artifacts.md#req-2922): A defect record MUST state why it carries the severity it does.
- [REQ-2923](artifacts.md#req-2923): A defect record MUST NOT record a priority.
- [REQ-2924](artifacts.md#req-2924): A defect record MUST carry its triage decision, including a decision that it wasn't a defect, so the same observation isn't reported again.
- [REQ-3240](artifacts.md#req-3240): The harness MUST check mechanically that a requirement stands alone without referring to a neighbour.
- [REQ-3242](artifacts.md#req-3242): The harness MUST check mechanically that a requirement writes a prohibition as a negated obligation and not as a negated requirement.

## code-host

- [REQ-2556](code-host.md#req-2556): The harness MUST take the field names it requests from the tool or the schema and not assume them.
- [REQ-2558](code-host.md#req-2558): The harness MUST NOT parse output intended for a person, and calls the interface beneath the tool where the tool offers no structured output.
- [REQ-2560](code-host.md#req-2560): A query the harness pages through MUST request the paging information it needs, or the harness reports the result as a first page.
- [REQ-2562](code-host.md#req-2562): Where a client offers both a converted and a literal form for a field value, the harness MUST choose between them deliberately rather than by default, because the conversion changes what the service receives.
- [REQ-2564](code-host.md#req-2564): The harness MUST cache reads from the code host.
- [REQ-2566](code-host.md#req-2566): The harness MUST read the limit and reset signals on every response.
- [REQ-2568](code-host.md#req-2568): The harness MUST account separately for each limit the service imposes, including limits on creating content, limits that differ by how the run is authenticated and limits that apply only inside an automated workflow.
- [REQ-2570](code-host.md#req-2570): The harness MUST report a forge status as passing, failing or pending, and MUST NOT collapse pending into either of the others.
- [REQ-2572](code-host.md#req-2572): Where a sequence of writes stops part way, the harness MUST report the result as partial, naming what succeeded.
- [REQ-2574](code-host.md#req-2574): The harness MUST report a permission failure with the endpoint it called, the permission that was missing and the reason the service gave for the refusal.
- [REQ-2576](code-host.md#req-2576): The harness MUST NOT change repository settings, branch protection, required checks or a team's workflow configuration unless asked to.
- [REQ-2578](code-host.md#req-2578): A wait the harness derives from a service's response MUST use the unit that service documents.
- [REQ-2580](code-host.md#req-2580): Where a service bills by query cost rather than by request count, the harness MUST ask few wide questions rather than many narrow ones.
- [REQ-2582](code-host.md#req-2582): The harness MUST record which form of authentication a run used.
- [REQ-2826](code-host.md#req-2826): A code host pack MUST be able to read a repository's issues, pull requests, conversation comments and review comments in full, as structured data.
- [REQ-2832](code-host.md#req-2832): Reading a code host's history MUST NOT write to the code host.
- [REQ-2906](code-host.md#req-2906): A pull request read from a code host MUST carry whether it was merged.
- [REQ-3226](code-host.md#req-3226): Where a response states a wait, the harness MUST wait exactly that long before retrying.
- [REQ-3228](code-host.md#req-3228): Where a service bills by query cost rather than by request count, the harness MUST NOT poll items individually.

## coding

- [REQ-1010](coding.md#req-1010): Every publicly reachable declaration MUST carry documentation.
- [REQ-1015](coding.md#req-1015): Where a language runs the examples in its documentation, the harness MUST prefer an executable example.
- [REQ-1890](coding.md#req-1890): Debugging MUST begin by reproducing the defect as small as it can be made, in a reproduction that is kept.
- [REQ-1892](coding.md#req-1892): The harness MUST record what the system actually does before it offers a cause.
- [REQ-1894](coding.md#req-1894): The harness MUST hold one falsifiable hypothesis at a time and test it by trying to refute it.
- [REQ-1896](coding.md#req-1896): Where the hypotheses are exhausted, the harness MUST bisect in place of guessing further.
- [REQ-1898](coding.md#req-1898): The evidence that closes a defect MUST be the reproduction failing before the change and passing after it.
- [REQ-1900](coding.md#req-1900): The harness MUST fix the cause of a defect, or say so where it has treated only the symptom.
- [REQ-1902](coding.md#req-1902): A defect that reveals a requirement to be wrong MUST be routed through amendment, never patched in the code.
- [REQ-2010](coding.md#req-2010): The harness MUST use a semantic edit for a symbol, a structural edit for a mechanical rewrite, one structural edit where one expresses the change in place of several textual ones, and a textual edit only for a literal.
- [REQ-2014](coding.md#req-2014): The harness MUST batch reads and edits that don't depend on each other.
- [REQ-2016](coding.md#req-2016): The harness MUST read the diagnostics for a file after editing it and before claiming anything about it.
- [REQ-2018](coding.md#req-2018): Evidence MUST come from the verification stages, never from a language server's diagnostics.
- [REQ-2070](coding.md#req-2070): A check whose assertion is weak or tautological, so that it would still pass against a wrong implementation, MUST be reported as a defect in the check, including by the code review of each change.
- [REQ-2072](coding.md#req-2072): Where the language and the pack support it, a pull request MUST add the tests for each plan step a program can check in a commit of their own, where they fail, before the commit that implements that step.
- [REQ-2074](coding.md#req-2074): Where the ecosystem provides mutation testing, the harness MUST be able to run it as an occasional check on whether the checks would catch a change.
- [REQ-2076](coding.md#req-2076): An obligation MUST be checked statically where it can be, behaviourally only where it can't, and by evaluation only where neither can.
- [REQ-2078](coding.md#req-2078): A check that wouldn't fail if its requirement were violated MUST be rewritten, never supplemented with another.

## dashboards

- [REQ-5600](dashboards.md#req-5600): A view of the method MUST take the chain, the requirements, the verification and the record's health from `paw` and git alone.
- [REQ-5602](dashboards.md#req-5602): A view that runs `paw` MUST show which binary and version it ran.
- [REQ-5604](dashboards.md#req-5604): A view MUST NOT show a record that `paw` read as empty as a record with nothing to do.
- [REQ-5606](dashboards.md#req-5606): When an artifact waits for a person's approval, the attention view MUST list it, with the command that approves it.
- [REQ-5608](dashboards.md#req-5608): When any session on the machine waits on a permission prompt or has gone idle, the attention view MUST list that session and what it waits for.
- [REQ-5610](dashboards.md#req-5610): A view MUST order its screen by urgency: what waits on a person first, then what fails or is unresolved, then the next step, then the rest.
- [REQ-5612](dashboards.md#req-5612): A view MUST NOT show an unresolved verification stage as passed.
- [REQ-5614](dashboards.md#req-5614): A view MUST show every state as a word or a symbol as well as a colour.
- [REQ-5616](dashboards.md#req-5616): When `NO_COLOR` is set to a non-empty value, a view MUST print no colour.
- [REQ-5618](dashboards.md#req-5618): A view MUST ask for a fresh confirmation before an action that is hard to reverse or visible outside the repository.
- [REQ-5620](dashboards.md#req-5620): A view MUST be able to start in a read-only mode in which no action that changes state is offered.
- [REQ-5622](dashboards.md#req-5622): When a view's source is missing, the view MUST say so and name the command that would produce the state.
- [REQ-5624](dashboards.md#req-5624): A view MUST show the age of every value it shows, and mark a value older than its refresh as stale.
- [REQ-5626](dashboards.md#req-5626): When its terminal is resized, a view MUST redraw at the new size, once for a batch of resizes.
- [REQ-5628](dashboards.md#req-5628): When its terminal is smaller than the view needs, the view MUST show one line saying so, never a clipped screen.
- [REQ-5630](dashboards.md#req-5630): A view MUST leave the terminal as it found it when it exits, when it panics and when it receives SIGTERM, SIGINT or SIGHUP.
- [REQ-5632](dashboards.md#req-5632): A view MUST NOT need a language runtime beyond what the harness's units carry.
- [REQ-5634](dashboards.md#req-5634): Each view MUST run with no other view running.
- [REQ-5636](dashboards.md#req-5636): The worktree view MUST list every worktree git lists, with what each installed worktree manager adds about it.
- [REQ-5638](dashboards.md#req-5638): The worktree view MUST say that a worktree created without git metadata can't be listed.
- [REQ-5640](dashboards.md#req-5640): A view that ties a process to an agent MUST show a process it can't tie to any agent as unowned.
- [REQ-5642](dashboards.md#req-5642): A hook that feeds a view MUST NOT block the session it runs in.
- [REQ-5644](dashboards.md#req-5644): A hook that feeds a view MUST record identifiers and states only, never a tool's input.
- [REQ-5646](dashboards.md#req-5646): A view of pull requests MUST read the code host only when a person asks it to refresh.
- [REQ-5648](dashboards.md#req-5648): A view of pull requests MUST show a check's pending state as unavailable until the harness can report pending.
- [REQ-5650](dashboards.md#req-5650): An agent's card MUST show what the agent does, why and what comes next only from the agent's own report, with that report's age.
- [REQ-5652](dashboards.md#req-5652): A view that the harness ships MUST NOT name a repository's domain, language or tools.
- [REQ-5654](dashboards.md#req-5654): The requirements view MUST group requirements by their topic.
- [REQ-5656](dashboards.md#req-5656): A view MUST show Pi's worktrees and subagents as unknown until a source describes them.
- [REQ-5658](dashboards.md#req-5658): A view MUST offer `?` for its keys, `j`, `k`, `h` and `l` as well as the arrow keys to move, and `/` to filter.
- [REQ-5660](dashboards.md#req-5660): "just dashboards which i put in rex myself"
- [REQ-5662](dashboards.md#req-5662): or rex"
- [REQ-5664](dashboards.md#req-5664): running agents with their subagents"
- [REQ-5666](dashboards.md#req-5666): but also claude/pi own subtrees"
- [REQ-5668](dashboards.md#req-5668): A view MUST run an action that only reads without asking for confirmation.
- [REQ-5670](dashboards.md#req-5670): The harness MUST let a repository supply a view of its own domain, which runs beside the harness's views.

## defects

- [REQ-0348](defects.md#req-0348): Defect work MUST have a path distinct from work on new behaviour.
- [REQ-0350](defects.md#req-0350): A defect MUST be recorded as evidence that a requirement is not met, never as new work needing a decision.
- [REQ-0352](defects.md#req-0352): A defect record MUST authorise work exactly as a decision record does.
- [REQ-0358](defects.md#req-0358): Triage of a defect MUST first answer whether a requirement in force covers the behaviour.
- [REQ-0360](defects.md#req-0360): Whether a requirement in force covers a defect's behaviour MUST decide which step of the chain the defect enters at.
- [REQ-0362](defects.md#req-0362): Research, a requirement or a decision that a defect prompts MUST cite the defect as what prompted it.
- [REQ-0364](defects.md#req-0364): A defect MUST carry a reproduction before it is triaged.
- [REQ-0368](defects.md#req-0368): The check that closes a defect MUST stay afterwards as a regression check.
- [REQ-0370](defects.md#req-0370): A defect closed as not a defect MUST record the reasoning, so the same report isn't triaged from scratch when it arrives again.
- [REQ-0372](defects.md#req-0372): A defect MUST record its severity.
- [REQ-0374](defects.md#req-0374): The harness MUST be able to report the proportion of work authorised by defects and not by decisions.
- [REQ-3174](defects.md#req-3174): A defect MUST carry a record of its own, unless a gate caught it and the same change closed it.
- [REQ-3232](defects.md#req-3232): The path for defect work MUST begin with reproduction.

## delegation

- [REQ-0810](delegation.md#req-0810): The harness MUST be able to delegate work to a subordinate agent whose context is built from the work's artifacts, and never from the conversation.
- [REQ-0812](delegation.md#req-0812): A delegated brief MUST state, without reference to anything outside it, what to build, the constraints that bind it, the interfaces it touches and what it must report back.
- [REQ-0814](delegation.md#req-0814): A brief MUST copy its constraints verbatim, and never summarise them.
- [REQ-0816](delegation.md#req-0816): A delegated result MUST be a short, structured report from a fixed set of outcomes, so that delegating doesn't refill the delegating context.
- [REQ-0818](delegation.md#req-0818): Delegated work MUST be reviewed by a separate agent that didn't do the work, dispatched as its own agent and never as a fork of the conversation that produced the work.
- [REQ-0819](delegation.md#req-0819): A delegation that reviews MUST be given a narrowed tool set, so a reviewer can't quietly become an implementer.
- [REQ-0822](delegation.md#req-0822): Repair MUST stop after a finite number of rounds, and never retry findings past that bound.
- [REQ-0823](delegation.md#req-0823): Findings left unresolved when repair reaches its bound MUST be recorded and handed to a person, and never dropped.
- [REQ-0824](delegation.md#req-0824): Where a delegated agent and its reviewer disagree, the disagreement MUST be resolved in a fresh context, and never inside the argument.
- [REQ-0826](delegation.md#req-0826): The harness MUST choose delegation only for context isolation or for independent tracks, and never because a task is large.
- [REQ-2972](delegation.md#req-2972): Knowledge such as a design lens or a language's idioms MUST be injected into the working context, and never dispatched as a separate agent.
- [REQ-2974](delegation.md#req-2974): Every dispatched agent MUST declare a ceiling on its turns, enforced by the runner and never asked of the model.
- [REQ-2976](delegation.md#req-2976): The harness MUST NOT treat a delegated agent as an isolation boundary.
- [REQ-2978](delegation.md#req-2978): Where a dispatched agent's permission request would reach a session with no person in it, the dispatch MUST expect the denial, and never wait on an answer.
- [REQ-2980](delegation.md#req-2980): An agent dispatched to implement in parallel MUST declare working-tree isolation, and never arrange a working directory for itself.
- [REQ-2982](delegation.md#req-2982): Whether a dispatched agent loads the project's instructions MUST be decided per agent, by whether the agent judges against the project's rules.
- [REQ-2984](delegation.md#req-2984): An agent with a narrow job MUST preload the units it needs, so the conversation that dispatched it doesn't pay for knowledge only the agent uses.
- [REQ-2988](delegation.md#req-2988): A dispatch MUST state the model and the effort it asks for.
- [REQ-3270](delegation.md#req-3270): Every agent a unit of the harness ships, packs included, MUST declare a tool list that is present, holds no `*`, and names neither `Agent` nor its earlier name `Task`, alone or with a restriction such as `Agent(worker)`.
- [REQ-3271](delegation.md#req-3271): Where a plugin's settings can set the session's nesting depth for delegation and the platform ranks them below the user's and the repository's settings, the harness MUST set the depth so that no subagent the main conversation dispatches can dispatch another.
- [REQ-3273](delegation.md#req-3273): A page that ships an agent MUST state which name reaches the unit's definition and which name reaches a repository's own agent of the same name.

## design-obligations

- [REQ-1230](design-obligations.md#req-1230): A design MUST state its ergonomic cost: who does more work, what queue it creates, what it interrupts and what happens if nobody attends to it for a month.
- [REQ-1231](design-obligations.md#req-1231): Each decision MUST leave the system working without anything not yet decided, so two choices that work only together are recorded as one decision.
- [REQ-1232](design-obligations.md#req-1232): Anything that accumulates and then requires a person MUST have an automatic drain where draining is safe.
- [REQ-1234](design-obligations.md#req-1234): Anything that accumulates MUST have a ceiling that reports once when exceeded.
- [REQ-1235](design-obligations.md#req-1235): The design step MUST order its decisions as increments on a working whole, the smallest usable system first, so that stopping after any of them leaves something that works.
- [REQ-1236](design-obligations.md#req-1236): A design that interrupts people MUST state its interruption budget.
- [REQ-1237](design-obligations.md#req-1237): A decision MUST state what works once it is accepted and what doesn't work yet.
- [REQ-1238](design-obligations.md#req-1238): A notification MUST fire once per condition and repeat only with new information.
- [REQ-1239](design-obligations.md#req-1239): Where a decision adds a capability, the system MUST go on working when that capability is absent.
- [REQ-1240](design-obligations.md#req-1240): A design MUST name every failure state the system can reach.
- [REQ-1242](design-obligations.md#req-1242): Each named failure state MUST name its next step and exactly one audience.
- [REQ-1244](design-obligations.md#req-1244): Where two failure states are deliberately indistinguishable, the design MUST say that it is deliberate.
- [REQ-1246](design-obligations.md#req-1246): Non-functional baselines such as latency, cost and size MUST live in one place per repository.
- [REQ-1248](design-obligations.md#req-1248): A design that is looser than a baseline MUST justify it.
- [REQ-1250](design-obligations.md#req-1250): A stated baseline MUST carry the reason for its number.
- [REQ-1252](design-obligations.md#req-1252): Exceeding a baseline MUST be recorded as a finding, never adopted as how the system behaves.
- [REQ-1254](design-obligations.md#req-1254): A design with a security-relevant boundary MUST state what is protected and who it is defended against, ordered by likelihood of causing damage.
- [REQ-1256](design-obligations.md#req-1256): Every surface a design adds MUST answer one question someone actually asked, and be named for that question and not for an entity.
- [REQ-1258](design-obligations.md#req-1258): The data behind a surface MUST be named before its shape is chosen.
- [REQ-2760](design-obligations.md#req-2760): A design MUST identify the person its work bottlenecks on and not require them in real time.
- [REQ-2762](design-obligations.md#req-2762): A design MUST show that the system survives two weeks without the person it depends on, losing no data and leaving no queue that can't be recovered.
- [REQ-2764](design-obligations.md#req-2764): A design MUST NOT create a backlog whose likely end is being approved unread.
- [REQ-2766](design-obligations.md#req-2766): A design MUST NOT create an alert that can't be acted on.
- [REQ-2768](design-obligations.md#req-2768): A confirmation MUST echo what the system inferred, not what the person supplied.
- [REQ-2770](design-obligations.md#req-2770): The names for failure states MUST be shared across the whole system.
- [REQ-2772](design-obligations.md#req-2772): A failure message MUST describe what the system couldn't do, not what the person did wrong.
- [REQ-2796](design-obligations.md#req-2796): Where the data behind a surface can't produce a number, the design MUST report it as unavailable and not promise it.

## diagrams

- [REQ-2290](diagrams.md#req-2290): A diagram MUST be written as text in the document that carries it, never embedded as an image.
- [REQ-2292](diagrams.md#req-2292): The default diagram notation MUST render where the corpus is read, with no build step, no plugin and no generated file.
- [REQ-2294](diagrams.md#req-2294): A diagram notation that needs a build step MUST NOT be used in the record.
- [REQ-2296](diagrams.md#req-2296): The diagram notation MUST be declared per repository.
- [REQ-2300](diagrams.md#req-2300): Everything a diagram asserts MUST be stated in prose beside it.
- [REQ-2302](diagrams.md#req-2302): A diagram MUST NOT carry an obligation or a reason.
- [REQ-2304](diagrams.md#req-2304): A diagram MUST be checked with the document that carries it, and a diagram that fails to parse fails that check.

## distribution

- [REQ-1480](distribution.md#req-1480): The harness MUST install through the standard plugin mechanism of the agent it targets, with no installer of its own.
- [REQ-1481](distribution.md#req-1481): Every contract between two units MUST be a file format or a command.
- [REQ-1482](distribution.md#req-1482): Each unit MUST declare the units it requires.
- [REQ-1483](distribution.md#req-1483): The harness MUST NOT depend on the order in which hooks from different units run, because the platform defines no such order.
- [REQ-1484](distribution.md#req-1484): An upgrade of the harness MUST NOT discard a repository's own configuration or artifacts.
- [REQ-1485](distribution.md#req-1485): The harness MUST publish its marketplace at one address that serves every release, so the platform's own update brings a person a later release with nothing downloaded by hand.
- [REQ-1486](distribution.md#req-1486): The machine-provisioning system already in use MUST be able to install and configure the harness with no human step.
- [REQ-1488](distribution.md#req-1488): Machine-specific or secret configuration MUST be supplied outside the repository and outside the installed harness files.
- [REQ-1490](distribution.md#req-1490): The harness MUST keep what is specific to Claude Code in the files the platform reads, the hook declarations, an agent definition's front matter and the plugin manifest, so a port to another agent that supports equivalent primitives rewrites those files and reuses the rest.
- [REQ-1492](distribution.md#req-1492): Material that is the same for every agent SHOULD be written once, not once for each agent.
- [REQ-1494](distribution.md#req-1494): Configuration the harness owns MUST be written in one declarative format, the same in every unit.
- [REQ-2990](distribution.md#req-2990): Every unit the harness ships MUST carry a version.
- [REQ-2992](distribution.md#req-2992): The harness MUST declare its public interface: the stages and their outcomes, the artifact kinds and their front matter, the record's paths and identifier formats, the profile's keys, the command surface and the evidence format.
- [REQ-2994](distribution.md#req-2994): The harness MUST stay at major version zero until its public interface stops moving.
- [REQ-2996](distribution.md#req-2996): A released version MUST NOT be modified, so every change ships as a new version.
- [REQ-2998](distribution.md#req-2998): A pack MUST declare the range of the kernel's contract version it depends on.
- [REQ-3000](distribution.md#req-3000): The harness MUST NOT store anything that must survive an upgrade under a unit's own installed root, because that path changes on update.
- [REQ-3002](distribution.md#req-3002): A changelog MUST be written for the person whose repository changes, never generated from commits.
- [REQ-3004](distribution.md#req-3004): A deprecation MUST be announced in one release and removed in a later one, with a deprecated front-matter field accepted beside its replacement throughout that window.
- [REQ-3006](distribution.md#req-3006): Where the harness recommends an installation, it MUST say how each unit the installed unit requires is enabled: the core unit by the platform, which keeps it enabled while the unit is on, and any other only by installing it beside the unit.
- [REQ-3160](distribution.md#req-3160): A unit's catalogue entry MUST link to that unit's documentation page.
- [REQ-3162](distribution.md#req-3162): A unit's catalogue entry MUST carry the fields the platform displays before an install: the description, the homepage, the repository, the licence and the keywords.
- [REQ-3168](distribution.md#req-3168): The command a person runs to check and query the record MUST be named `paw`.
- [REQ-3190](distribution.md#req-3190): The unit that runs the method and checks the record MUST be named `meow-flow`.
- [REQ-3194](distribution.md#req-3194): A unit's catalogue description MUST state what the unit does for the reader.
- [REQ-3196](distribution.md#req-3196): A unit's description MUST agree across its plugin manifest, its plugin page, its package manifest and its package page, held by a check that fails naming each copy that differs.

## documentation

- [REQ-0287](documentation.md#req-0287): Documentation MUST be checked as well as written: every example runs as written, every link resolves and its reference agrees with the interface it describes.
- [REQ-0289](documentation.md#req-0289): A documentation check MUST run in one of the five verification stages and not as a mechanism of its own, so documentation fails the same way code does.
- [REQ-1950](documentation.md#req-1950): The kind of a document MUST be named before it is written, from a fixed set covering the tutorial, the how-to guide, the reference and the explanation.
- [REQ-1952](documentation.md#req-1952): A document MUST NOT serve two kinds at once.
- [REQ-1954](documentation.md#req-1954): A how-to guide MUST NOT carry its own justification.
- [REQ-1956](documentation.md#req-1956): Reference material for a public interface MUST be generated from the documentation comments on that interface, not written by hand.
- [REQ-1958](documentation.md#req-1958): Documentation MUST be organised around what a reader is trying to do, not around the shape of the source tree.
- [REQ-1960](documentation.md#req-1960): A repository's introductory document MUST first state what the project is and then give a quick start that works, with no promotional material.
- [REQ-1962](documentation.md#req-1962): The harness MUST apply the documentation style a repository declares once, and no default style of its own.
- [REQ-2834](documentation.md#req-2834): A review of a quick start MUST follow it on a clean machine, and where that is impossible, report that the quick start was read and not run.
- [REQ-2838](documentation.md#req-2838): A document MUST state the version of the thing it describes.
- [REQ-3130](documentation.md#req-3130): A document written for the people using a project MUST NOT carry a record identifier, a record artifact kind or a record's status.
- [REQ-3132](documentation.md#req-3132): Documentation MUST NOT describe material that does not exist yet.
- [REQ-3134](documentation.md#req-3134): Where part of a project is planned and unbuilt, the documentation index MUST say so, and not leave the reader to infer it from a missing page.
- [REQ-3136](documentation.md#req-3136): Every unit the harness ships MUST have a documentation page of its own, stating what the unit does, what it adds to a session and how to invoke it.
- [REQ-3138](documentation.md#req-3138): A unit's documentation page MUST ship inside that unit.
- [REQ-3140](documentation.md#req-3140): A project's documentation MUST cover an introduction, a tutorial, the reader's tasks, reference, explanation and troubleshooting, and record each kind it does not carry as absent, with the reason.
- [REQ-3144](documentation.md#req-3144): The repository MUST carry a route file for agents in the published format for one, listing the documentation as links under a summary, with the links an agent can skip marked optional.
- [REQ-3146](documentation.md#req-3146): The route file for agents MUST link to material held elsewhere in the repository and not restate it.
- [REQ-3148](documentation.md#req-3148): A document written for the people using a project MUST NOT cite the record as its own explanation.
- [REQ-3150](documentation.md#req-3150): A document MAY repeat what another document states, where sending the reader away would cost them the page they are on.
- [REQ-3152](documentation.md#req-3152): A change that outdates a document MUST, in the same change, update that document or, where it can't, delete it or mark it stale.
- [REQ-3154](documentation.md#req-3154): The documentation index MUST state, for each document it lists, what that document answers and which reader it was written for.

## evidence

- [REQ-0450](evidence.md#req-0450): A claim that work is done MUST cite evidence: the command that ran, its result and the identifier of what it closes.
- [REQ-0452](evidence.md#req-0452): Evidence MUST record the state of the tree at which it was collected.
- [REQ-0454](evidence.md#req-0454): Any modification of the tree MUST invalidate evidence collected before it.
- [REQ-0456](evidence.md#req-0456): The harness MUST be able to report, for any claim it has made in the current work, the evidence behind it.
- [REQ-0458](evidence.md#req-0458): The harness MUST report outcomes faithfully, including partial completion, skipped steps and checks it couldn't run.
- [REQ-0460](evidence.md#req-0460): Coverage MUST NOT be cited as evidence that a requirement is met.
- [REQ-0462](evidence.md#req-0462): A check MUST name by identifier the requirement it proves.
- [REQ-0464](evidence.md#req-0464): Every requirement MUST be covered by at least one check that would fail if the requirement were violated.
- [REQ-0466](evidence.md#req-0466): A failure path MUST be checked as precisely as the success path it accompanies.

## gates-and-approval

- [REQ-0390](gates-and-approval.md#req-0390): Where a step's output requires approval, the harness MUST stop after producing it without continuing on its own answer, or, where a person asked for the decision to land in one pull request, stop once at that pull request.
- [REQ-0392](gates-and-approval.md#req-0392): A pending approval MUST be recorded durably, naming the artifact, the step and the state of the work when it was raised.
- [REQ-0394](gates-and-approval.md#req-0394): A session beginning with a pending approval MUST report it before doing anything else.
- [REQ-0396](gates-and-approval.md#req-0396): An approval MUST be recorded against a specific version of the artifact.
- [REQ-0398](gates-and-approval.md#req-0398): A change to an approved artifact MUST invalidate its approval.
- [REQ-0400](gates-and-approval.md#req-0400): The harness MUST NOT treat silence, a change of subject or an unrelated instruction as approval.
- [REQ-0402](gates-and-approval.md#req-0402): An approval MUST survive the end of a session.

## helpers

- [REQ-1170](helpers.md#req-1170): The harness MUST ship executable helpers as part of itself.
- [REQ-1172](helpers.md#req-1172): The harness MUST use a helper for every mechanical determination, such as a set difference, coverage, staleness, resolution, a count or a match, and leave only judgement to the model.
- [REQ-1174](helpers.md#req-1174): A helper MUST report facts and leave their meaning to the model's judgement and a person's approval.
- [REQ-1176](helpers.md#req-1176): A helper MUST only make work cheaper, so that the work stays possible without it.
- [REQ-1178](helpers.md#req-1178): A helper's output MUST be evidence: the command, its output and the tree revision.
- [REQ-1180](helpers.md#req-1180): Where a helper's answer contradicts what is otherwise visible, the harness MUST say so.
- [REQ-1182](helpers.md#req-1182): A helper MUST make exactly one determination.
- [REQ-1184](helpers.md#req-1184): A helper's output MUST be structured and stable, so that a change to it is a change to a contract.
- [REQ-1186](helpers.md#req-1186): Helpers MUST be covered by the same verification stages as any other code the harness ships.
- [REQ-1190](helpers.md#req-1190): Where a hook can run a helper before the model reads a command, the harness MUST run the helper from the hook and spend no turns computing its output.
- [REQ-2590](helpers.md#req-2590): The harness MUST record which search mode produced a result.
- [REQ-2592](helpers.md#req-2592): The harness MUST assert that something is absent only from a search that examines everything, and never from one that ranks.
- [REQ-2594](helpers.md#req-2594): Where a search returns fragments, the harness MUST cite the file and the section.
- [REQ-2595](helpers.md#req-2595): The harness MUST NOT report a count of hits as a count of places.
- [REQ-2596](helpers.md#req-2596): The harness MUST treat a search index as a cache, refreshing it before a negative result is relied on.
- [REQ-2597](helpers.md#req-2597): The harness MUST report a result from a local index as a fact about this machine, and never as a property of the project.
- [REQ-2598](helpers.md#req-2598): The harness MUST leave a packer's credential check enabled, and never pack under a repository setting that disables it.
- [REQ-2600](helpers.md#req-2600): The harness MUST treat a credential check as a filter and never as proof, so the prohibition on reading or transmitting secret material holds whatever the check reports.
- [REQ-2602](helpers.md#req-2602): Where a pack was produced in a mode that removes content, the harness MUST record the mode with every finding drawn from the pack.
- [REQ-2604](helpers.md#req-2604): The harness MUST check a pack's size against the budget it will be read under before sending it.
- [REQ-2606](helpers.md#req-2606): The harness MUST write the exclusions it needs to a file only the harness reads, and never to a file the repository uses for another purpose.
- [REQ-2607](helpers.md#req-2607): The harness MUST disclose every exclusion with the pack it applies to.
- [REQ-2608](helpers.md#req-2608): Where a helper documents no machine-readable output, the harness MUST use the helper only to perform operations.
- [REQ-2610](helpers.md#req-2610): The harness MUST NOT call a command that bundles several decisions the method reserves for itself, such as one that writes a message, commits, rebases and removes a working tree together.
- [REQ-2612](helpers.md#req-2612): The harness MUST NOT accept a commit message a tool generated.
- [REQ-2614](helpers.md#req-2614): Where signatures are required, the harness MUST NOT use a workflow that rebases automatically after signing.
- [REQ-2616](helpers.md#req-2616): The harness MUST NOT cite a model-generated summary as evidence.
- [REQ-2618](helpers.md#req-2618): The harness MUST NOT remove a working tree in the background.
- [REQ-2620](helpers.md#req-2620): Where the harness shares files between working trees, it MUST share only ignored build output, never tracked source.
- [REQ-2840](helpers.md#req-2840): Where the harness answers a symbol question through a language server, it MUST name the request that produced the answer, so the answer's provenance is visible.
- [REQ-2842](helpers.md#req-2842): The harness MUST check that a language server supports a feature before using it, reading the announced capabilities defensively.
- [REQ-2844](helpers.md#req-2844): The harness MUST prepare a rename through a language server before applying it, so an impossible rename is refused and never half applied.
- [REQ-2846](helpers.md#req-2846): The harness MUST keep three answer sources distinct, an answer from a language server, one from search because no server is available and one from search because the server lacks the capability, and never present a search result as a server's answer.
- [REQ-2848](helpers.md#req-2848): The harness MUST wait for a language server that is starting, and never treat it as absent.
- [REQ-2930](helpers.md#req-2930): Where a helper's answer contradicts what is otherwise visible, the harness MUST NOT defer to the helper.
- [REQ-2932](helpers.md#req-2932): Where a search returns fragments, the harness MUST read the text around a fragment before quoting it.
- [REQ-2934](helpers.md#req-2934): The harness MUST resolve each hit from a search index back to its file before citing it.
- [REQ-2936](helpers.md#req-2936): The harness MUST report a repository configured to disable a packer's credential check.
- [REQ-2938](helpers.md#req-2938): Where a pack was produced in a mode that removes content, the harness MUST use the pack only for questions about structure.
- [REQ-3076](helpers.md#req-3076): The harness MUST divide a pack that would be truncated under the budget it will be read under before sending it.
- [REQ-3078](helpers.md#req-3078): Where a helper documents no machine-readable output, the harness MUST read state from the documented output of the tool that owns that state.
- [REQ-3082](helpers.md#req-3082): The harness MUST show a model-generated summary only where a person is reading a list.
- [REQ-3088](helpers.md#req-3088): Where the harness shares files between working trees, it MUST report where the filesystem can't support the sharing.

## keeping-artifacts-current

- [REQ-0690](keeping-artifacts-current.md#req-0690): A stored status MUST be updated in the same change that moves the work it describes.
- [REQ-0694](keeping-artifacts-current.md#req-0694): When work shows that a requirement or a decision is wrong, the correction MUST be written back into that artifact.
- [REQ-0696](keeping-artifacts-current.md#req-0696): A correction to an approved artifact MUST go through the amendment path, which gives the replacement a new identifier and leaves the change reviewable on its own.
- [REQ-0704](keeping-artifacts-current.md#req-0704): Checking the record MUST report each artifact whose recorded state contradicts the tree.
- [REQ-0710](keeping-artifacts-current.md#req-0710): Checking the record MUST report a requirement with no check.
- [REQ-0716](keeping-artifacts-current.md#req-0716): The requirements set MUST stay extensible after approval, each new requirement entering with a new identifier.
- [REQ-3008](keeping-artifacts-current.md#req-3008): A change to the record's shape MUST run as expand, migrate and contract.
- [REQ-3009](keeping-artifacts-current.md#req-3009): The release that removes an old form of the record MUST be named when the new form is introduced.
- [REQ-3010](keeping-artifacts-current.md#req-3010): A retired field name or vocabulary value MUST NOT be reused.
- [REQ-3011](keeping-artifacts-current.md#req-3011): The method MUST record its retired field names and vocabulary values.
- [REQ-3012](keeping-artifacts-current.md#req-3012): A new obligation on existing artifacts MUST be either migrated or explicitly grandfathered.
- [REQ-3014](keeping-artifacts-current.md#req-3014): A bulk migration MUST edit structured data as structured data and links as links, never by text substitution.
- [REQ-3016](keeping-artifacts-current.md#req-3016): Where no parser is available, a migration MUST be made smaller, not cleverer.
- [REQ-3018](keeping-artifacts-current.md#req-3018): A migration MUST be split into separately reviewable parts.
- [REQ-3019](keeping-artifacts-current.md#req-3019): A migration MUST keep its mechanical part separate from its editorial part.
- [REQ-3020](keeping-artifacts-current.md#req-3020): A migration MUST report a count of the artifacts before and after, because a lost artifact is lost silently and every check still passes.
- [REQ-3230](keeping-artifacts-current.md#req-3230): Checking the record MUST report a check citing a requirement that doesn't exist.

## licensing

- [REQ-1008](licensing.md#req-1008): The harness MUST give code the licence and copyright header the repository declares, in the declared form and never in a default form of its own.
- [REQ-1016](licensing.md#req-1016): The form of the licence header MUST be declarable per repository.
- [REQ-1020](licensing.md#req-1020): Where a repository declares licence headers, the harness MUST be able to apply them to documents as well as to code, by a means the document's format permits.
- [REQ-1022](licensing.md#req-1022): A licence declaration MUST carry both the copyright and the licence identifier.
- [REQ-3058](licensing.md#req-3058): Every file the project owns MUST be covered by a licensing declaration, either a header in the file or a pattern in the bulk declaration.
- [REQ-3060](licensing.md#req-3060): Where prose is declared in bulk and not by a header in each file, the cost of doing so MUST be stated.
- [REQ-3062](licensing.md#req-3062): A check MUST enforce that the licence directory contains only licences in use, so a licence that stops being used has its text removed.
- [REQ-3064](licensing.md#req-3064): Licensing, authorship and build provenance MUST be reported as three separate claims.
- [REQ-3066](licensing.md#req-3066): The harness MUST NOT declare a licence on a project's behalf.
- [REQ-3068](licensing.md#req-3068): The harness MUST NOT rewrite an existing licence header.
- [REQ-3070](licensing.md#req-3070): A copyright line MUST NOT be treated as attribution to a tool, so the attribution ban doesn't reach it.
- [REQ-3236](licensing.md#req-3236): The harness MUST write licensing in the style the repository already uses.
- [REQ-3238](licensing.md#req-3238): Where the repository declares no licence, the harness MUST report that it declares none.

## long-runs

- [REQ-0870](long-runs.md#req-0870): An unattended run MUST repeat iterations of `/meow-flow:run` until `paw status` reports no requirement and no defect open, where a postponed requirement doesn't count as open, or until it reaches its iteration ceiling or its time limit.
- [REQ-0874](long-runs.md#req-0874): A run MUST NOT extend its own completion condition or its own bounds.
- [REQ-0876](long-runs.md#req-0876): A run's bounds, such as the iteration ceiling and the time limit, MUST be enforced by the program that holds the loop, and never requested of the model.
- [REQ-0882](long-runs.md#req-0882): A run MUST carry its progress across iterations in a durable file and the record, and never in the conversation.
- [REQ-0884](long-runs.md#req-0884): Whether a run has finished MUST be computed by a program from the record at the current tree revision, and never taken from a model's judgement.
- [REQ-0886](long-runs.md#req-0886): A run MUST end as stuck, naming the counts, after two consecutive iterations in which the tree is unchanged and no count of open requirements or open defects fell.
- [REQ-0890](long-runs.md#req-0890): A person MUST be able to stop a run at any point.
- [REQ-0892](long-runs.md#req-0892): A stopped run MUST leave the repository inspectable, with a log of what each iteration changed.
- [REQ-0894](long-runs.md#req-0894): An unattended run MUST be startable only by a person, and never by the model on its own initiative.
- [REQ-2654](long-runs.md#req-2654): Each iteration of a run MUST end in a recorded, consistent state.
- [REQ-2656](long-runs.md#req-2656): Cancelling a run MUST NOT revert what the run did.
- [REQ-2658](long-runs.md#req-2658): A run MUST record whether it finished, reached a bound, was stuck or was cancelled as distinct endings.
- [REQ-2660](long-runs.md#req-2660): The command that stops a run MUST NOT be available to the harness.
- [REQ-3700](long-runs.md#req-3700): A run MUST start, repeat and end inside the Claude Code session where a person starts it, with no command run outside that session.
- [REQ-3702](long-runs.md#req-3702): Each iteration MUST receive the same frozen prompt and the path of the run's progress file from the program that holds the loop.
- [REQ-3712](long-runs.md#req-3712): A prompt a person sends while a run is active, other than the start command, MUST end the run as cancelled.
- [REQ-3726](long-runs.md#req-3726): A start command that omits the iteration ceiling or the time limit MUST run with that bound's default.
- [REQ-3728](long-runs.md#req-3728): A run MUST state the bounds it runs under, defaults included, before its first iteration.
- [REQ-3730](long-runs.md#req-3730): A start command that names `--tokens` MUST start the run with a notice that the bound no longer exists, and the notice is withdrawn in the release after the one that adds it.
- [REQ-3732](long-runs.md#req-3732): A run MUST NOT end because of a count of tokens.
- [REQ-3754](long-runs.md#req-3754): Where a run is cancelled, it MUST record who cancelled it and when.

## memory

- [REQ-1600](memory.md#req-1600): The harness MUST search its own record before generating a solution.
- [REQ-1601](memory.md#req-1601): Retrieval MUST use specific queries.
- [REQ-1602](memory.md#req-1602): Retrieval MUST return identifiers and headings first, and whole documents only on request.
- [REQ-1604](memory.md#req-1604): The harness MUST NOT keep a memory store separate from its artifacts.
- [REQ-1606](memory.md#req-1606): A decision found by retrieval MUST be followed or amended, and never silently ignored.
- [REQ-1608](memory.md#req-1608): A durable finding MUST be written back into an artifact, because otherwise it is lost with the conversation.
- [REQ-2662](memory.md#req-2662): A recorded insight MUST NOT be edited once written.
- [REQ-2664](memory.md#req-2664): Retrieval MUST issue independent queries in parallel.

## onboarding

- [REQ-1540](onboarding.md#req-1540): The harness MUST be able to bring an existing repository into the method by reading its documentation, its existing harness and its code, and recovering from them the specification, the vision and the constitution.
- [REQ-1544](onboarding.md#req-1544): Onboarding MUST NOT invent a requirement or a decision.
- [REQ-1546](onboarding.md#req-1546): Onboarding MUST trace every recovered statement to the file it came from, and drop a statement it can't trace in place of softening it.
- [REQ-1548](onboarding.md#req-1548): Onboarding MUST give every recovered statement a confidence.
- [REQ-1550](onboarding.md#req-1550): Onboarding MUST deliver what it couldn't determine as a gap, and never omit it.
- [REQ-1552](onboarding.md#req-1552): Onboarding MUST read an existing harness as evidence before anything replaces it.
- [REQ-1554](onboarding.md#req-1554): Onboarding MUST report which stages resolve before anything else.
- [REQ-1556](onboarding.md#req-1556): Onboarding MUST give every existing document exactly one outcome before the harness deletes it: migrated to a named artifact, cited as a source, superseded by a named artifact, or discarded with a recorded reason.
- [REQ-1558](onboarding.md#req-1558): Onboarding MUST stop at an approval, handing over the gap list and the outcome of every existing document.
- [REQ-1560](onboarding.md#req-1560): The harness MUST be able to write a profile and a constitution into a repository that has neither.
- [REQ-1561](onboarding.md#req-1561): Where a repository is inconsistent about a convention, the step that writes a profile MUST report the inconsistency without choosing one of the variants.
- [REQ-1562](onboarding.md#req-1562): The step that writes a profile MUST record the repository's existing layout and templates in place of imposing new ones.
- [REQ-1563](onboarding.md#req-1563): The step that writes a profile MUST write only the files the harness owns, never creating a unit of work, running a stage, installing anything that changes what other tools do or editing a file the repository already keeps.
- [REQ-1564](onboarding.md#req-1564): The step that writes a profile MUST be re-runnable.
- [REQ-3092](onboarding.md#req-3092): Onboarding MUST report an observed convention as a frequency offered as a decision, never asserted as a rule.
- [REQ-3094](onboarding.md#req-3094): Onboarding MUST NOT rewrite an existing file to match a convention the repository hasn't adopted.
- [REQ-3096](onboarding.md#req-3096): Onboarding MUST produce adoption as a sequence of steps that each leave the repository working, and not as a target state.
- [REQ-3098](onboarding.md#req-3098): The harness MUST report coverage over an empty record as zero, and never as complete.
- [REQ-3110](onboarding.md#req-3110): Onboarding MUST recover as a draft requirement each obligation that the repository's documents, issues or pull requests state, citing the statement it came from.
- [REQ-3112](onboarding.md#req-3112): Onboarding MUST recover as a draft decision each choice that a document, an issue or a pull request records together with the alternative it rejected, citing the discussion.
- [REQ-3114](onboarding.md#req-3114): Onboarding MUST write each recovered requirement and decision as a draft.
- [REQ-3116](onboarding.md#req-3116): Onboarding MUST migrate each record a repository keeps in a format of its own to the artifact kind that holds it.
- [REQ-3118](onboarding.md#req-3118): Once the onboarding report is approved, the harness MUST be able to remove each document the report marks migrated, superseded or discarded.
- [REQ-3120](onboarding.md#req-3120): Removing onboarded documents MUST keep each document the onboarding report marks as cited, because removing it breaks the citation.
- [REQ-3122](onboarding.md#req-3122): Removing onboarded documents MUST refuse to run while the onboarding report isn't approved.
- [REQ-3124](onboarding.md#req-3124): Removing onboarded documents MUST refuse to remove a migrated or superseded document whose destination resolves to no artifact.
- [REQ-3126](onboarding.md#req-3126): Removing onboarded documents MUST report the number of documents before and after, and each path it removed.
- [REQ-3128](onboarding.md#req-3128): Where no code host pack is installed, onboarding MUST report the code host's history as unread and name the pack that would read it.
- [REQ-3234](onboarding.md#req-3234): Whenever the step that writes a profile overwrites an existing profile, it MUST say what changed.
- [REQ-3244](onboarding.md#req-3244): Onboarding MUST NOT recover a requirement from code alone.

## packs

- [REQ-2410](packs.md#req-2410): Where a pack resolves a stage to a tool that covers less than the ecosystem's default, the pack MUST run the remainder as well or report what is no longer checked.
- [REQ-2412](packs.md#req-2412): Where a language runs the examples in its documentation as tests, the test stage MUST run them, never resolving to a runner that silently omits them.
- [REQ-2414](packs.md#req-2414): Where a language ships a detector for the defect class its programs most often have, the test stage MUST enable it by default, with any repository that turns it off having that recorded.
- [REQ-2416](packs.md#req-2416): A pack MUST collect a stage's result in the machine-readable report format the ecosystem provides for it, and where none exists, say that the result is captured output.
- [REQ-2418](packs.md#req-2418): Where a stage's tool writes files that are deleted unless the run asks for them, the pack MUST ask for them and name where they were kept.
- [REQ-2420](packs.md#req-2420): Where several tools serve one stage in an ecosystem, the pack MUST resolve the stage from what the repository configured, never choosing between them on its own.
- [REQ-2422](packs.md#req-2422): A pack MUST NOT enable a lint group, a strictness setting or an analysis level the repository didn't ask for.
- [REQ-2424](packs.md#req-2424): A pack MUST read a tool's configuration as structured data, never as text.
- [REQ-2426](packs.md#req-2426): Where a project declares an environment or a package manager, the pack MUST invoke tools through it, never through whatever the shell resolves.
- [REQ-2428](packs.md#req-2428): Where a repository pins a toolchain version, the pack MUST report any difference between the pinned version and the one installed.
- [REQ-2430](packs.md#req-2430): The harness MUST NOT apply a fix that the tool producing it classifies as unsafe.
- [REQ-2432](packs.md#req-2432): When a pack reports a stage as clean, it MUST report which rule groups or analyses were enabled and, where the tool suppresses findings below a level by default, the level it ran at.
- [REQ-2434](packs.md#req-2434): Where a stage's meaning depends on settings, not on the command, the pack MUST read those settings and report a setting that is absent as a finding.
- [REQ-2436](packs.md#req-2436): A supply-chain check MUST state whether it covers transitive dependencies and whether it reports presence or reachability.
- [REQ-2438](packs.md#req-2438): A check that failed because a source couldn't be reached or was misconfigured MUST be reported as such, never as a finding about the work.
- [REQ-2440](packs.md#req-2440): A suggestion that code could use a newer feature MUST be reported during a check, never applied.
- [REQ-2442](packs.md#req-2442): A stage MUST NOT leave files in the working tree, so where its tool writes output by default, the pack directs that output to a directory outside the tree, one for each working tree.
- [REQ-2446](packs.md#req-2446): Where a language is evaluated by a host or has several implementations, the pack MUST report every stage unresolved until it has detected which one applies.
- [REQ-2448](packs.md#req-2448): Where a build step has a prerequisite that another form of the same step performs implicitly, the pack MUST perform that prerequisite explicitly.
- [REQ-2450](packs.md#req-2450): A pack MUST state which of an ecosystem's generated files are project state to be committed and which are cache to be ignored.
- [REQ-2452](packs.md#req-2452): Where a document format renders differently between targets, the repository MUST declare which target its documents are written for.
- [REQ-2454](packs.md#req-2454): A check that can fail for a reason outside the repository MUST declare its offline behaviour, its retries and whether it uses a cached result.

## permanence

- [REQ-0237](permanence.md#req-0237): An author MUST write only the upward relation of an artifact, so a decision names the requirements it addresses and a requirement never names its decision.
- [REQ-0610](permanence.md#req-0610): Exactly three kinds of document MUST be living: the vision, the constitution and the specification.
- [REQ-0611](permanence.md#req-0611): The vision MUST be readable in one sitting, because a vision nobody re-reads settles no argument.
- [REQ-0612](permanence.md#req-0612): A living document MUST NOT carry its own history, such as a tombstone, superseded wording, an account of what was once intended or a statement no longer true.
- [REQ-0614](permanence.md#req-0614): The vision MUST be one project-level document.
- [REQ-0616](permanence.md#req-0616): The vision MUST name who the project is for.
- [REQ-0618](permanence.md#req-0618): The vision MUST name what those people would otherwise do, because an audience with no alternative isn't an audience.
- [REQ-0620](permanence.md#req-0620): The vision MUST name what the project will not do, because a vision with no non-goals can't be cited against a proposal.
- [REQ-0622](permanence.md#req-0622): Approval MUST NOT freeze a living document, which is revised afterwards and differs from a record in exactly that.
- [REQ-0624](permanence.md#req-0624): Where a decision contradicts the vision, the harness MUST report that one of the two is stale.
- [REQ-0626](permanence.md#req-0626): A record MUST stay editable while its status is draft and freeze when it is approved.
- [REQ-0628](permanence.md#req-0628): A withdrawal MUST name the decision that withdrew the statement, so the reasoning survives where the statement doesn't.
- [REQ-0638](permanence.md#req-0638): Every artifact MUST carry an identifier of its own, distinct from the identifiers of the statements inside it.
- [REQ-0640](permanence.md#req-0640): An artifact's identifier MUST name its kind, so that a citation says what it cites without resolving it.
- [REQ-0642](permanence.md#req-0642): The harness MUST resolve a citation from the identifier alone, with no path, because a path changes when a repository is reorganised and a citation has to survive that.
- [REQ-0644](permanence.md#req-0644): An artifact MUST declare its relations in its metadata as bare identifiers, and not as prose or links.
- [REQ-0646](permanence.md#req-0646): The relation vocabulary MUST be fixed and small.
- [REQ-0650](permanence.md#req-0650): The harness MUST derive the downward relation.
- [REQ-0652](permanence.md#req-0652): The harness MUST resolve an identifier to its artifact.
- [REQ-0654](permanence.md#req-0654): Checking the record MUST report every identifier in a relation that resolves to no existing artifact.
- [REQ-0666](permanence.md#req-0666): A project MUST be able to declare an artifact kind of its own without modifying the harness.
- [REQ-0667](permanence.md#req-0667): Where a declared artifact kind states which kinds it outranks, checking the record MUST report a conflict across that order and not resolve it silently.
- [REQ-0668](permanence.md#req-0668): A declared kind MUST state its identifier prefix, whether it is a record or living, and the template it is written from.
- [REQ-0670](permanence.md#req-0670): A declared kind MUST inherit every general obligation, so that extending the harness is never a way to opt out of the method.
- [REQ-0672](permanence.md#req-0672): An artifact other than the vision MUST NOT keep a copy of the vision.
- [REQ-0674](permanence.md#req-0674): Where a decision contradicts the vision, the harness MUST NOT proceed with both.
- [REQ-0676](permanence.md#req-0676): An artifact's identifier MUST be allocated once and never reused, even after the artifact is deleted.
- [REQ-0678](permanence.md#req-0678): The harness MUST report every artifact that cites a given identifier.

## pi-packages

- [REQ-4100](pi-packages.md#req-4100): Every unit the marketplace lists MUST ship as a Pi package under the `@meowshed` scope, carrying that unit's skills, launcher, extension and supporting files and declaring its resources under the `pi` key of its `package.json`.
- [REQ-4104](pi-packages.md#req-4104): Each Claude Code hook a unit ships MUST map to a Pi event handler registered with `pi.on()` that has the same effect, blocking, feedback or pass-through: `SessionStart` to `session_start`, `PreToolUse` on any tool the model calls, Bash included, to `tool_call`, `PreToolUse` on Bash also to `user_bash` for a command the person types with `!`, and `PostToolUse` to `tool_result`.
- [REQ-4106](pi-packages.md#req-4106): Where a Claude Code hook runs a native binary, the Pi event handler MUST run the same binary with the same arguments and read its result as the hook does: exit 0 passes through, exit 2 is feedback to the model, and any other non-zero exit with output blocks.
- [REQ-4108](pi-packages.md#req-4108): The `@meowshed/meow-core` extension, and no other package's extension, MUST add the reply shape to the system prompt guidelines from its `before_agent_start` handler.
- [REQ-4112](pi-packages.md#req-4112): A Pi tool that makes a nested model call MUST pass the reply shape as that call's system prompt, from a copy bundled in its own package.
- [REQ-4114](pi-packages.md#req-4114): Each Pi package MUST declare `@earendil-works/pi-coding-agent` and the other host packages Pi supplies, `@earendil-works/pi-ai`, `@earendil-works/pi-agent-core`, `@earendil-works/pi-tui` and `typebox`, in `peerDependencies` with a `"*"` range and never in `dependencies`.
- [REQ-4126](pi-packages.md#req-4126): Where a Pi extension must run its handler for an event before another extension's, its package MUST declare that order in its documentation, as the order of the settings' `packages` list.
- [REQ-4130](pi-packages.md#req-4130): A Pi package MUST carry inside its own directory every prompt, fragment, template and supporting file its extension or skills load at runtime, and resolve no path outside the package root.
- [REQ-4132](pi-packages.md#req-4132): A skill in a Pi package MUST name its unit's binary by its plain command name and a supporting file by its path relative to the skill's own directory, never through `${CLAUDE_SKILL_DIR}`.
- [REQ-4138](pi-packages.md#req-4138): The repository's source control MUST ignore the platform binaries an install script downloads into a package's `bin/` directory, so no commit carries a binary fetched at install time.
- [REQ-4142](pi-packages.md#req-4142): The continuous integration MUST build all six targets of the native tool on Linux runners, the musl targets natively, the Windows targets through cargo-xwin and the darwin targets through osxcross, signing every darwin binary ad hoc before it is packed.
- [REQ-4146](pi-packages.md#req-4146): A tag named `<unit>-v<version>` pushed from the trunk MUST release that unit to both registries, the Claude release packing the marketplace archive and the Pi release publishing the npm package, each skipping what its registry already holds.
- [REQ-4148](pi-packages.md#req-4148): A unit's version MUST name the same content on every agent platform that ships the unit.
- [REQ-4610](pi-packages.md#req-4610): The build MUST emit the shared native executable as `paw` for every supported target, with every release archive and installer keeping that name, including the platform extension on Windows.
- [REQ-4612](pi-packages.md#req-4612): Every unit's launcher MUST resolve the all-features `paw` executable through the core distribution, never through its own wrapper.
- [REQ-4614](pi-packages.md#req-4614): A change to a unit's shared behaviour, skills, public contract or user-facing documentation MUST update its Claude Code plugin and its Pi package in the same pull request, with both manifests at the same version.
- [REQ-4616](pi-packages.md#req-4616): The `meow-loop` Pi extension MUST run a run through the native subcommands the Claude Code hooks run: its `meow-loop:run` command starts the run, every other submitted input goes to the runner's `prompt` subcommand and so ends the run `cancelled`, and at the settle boundary the runner's `stop` subcommand decides whether the run continues, with the frozen prompt it names carried into the session when it does.
- [REQ-4618](pi-packages.md#req-4618): The prose reviewer MUST map to a registered Pi tool, `meow-prose-review`, whose nested model call inlines the writing standard read at load from the package's own `skills/writing/` and runs on the model `MEOW_NESTED_MODEL` names, or else on glm 5.3 flash.
- [REQ-4622](pi-packages.md#req-4622): A package's page MUST mirror its unit's page, held by the same check that holds a unit's description to its copies.
- [REQ-4624](pi-packages.md#req-4624): A unit's launcher, and a Pi extension that only puts that launcher on the path, MUST be generated from one template by a program of this repository, never written by hand for each unit.
- [REQ-4626](pi-packages.md#req-4626): A unit's tag MUST be cut from the marketplace release's tree, at most once per release.
- [REQ-4628](pi-packages.md#req-4628): A unit's release MUST NOT move a version already on the npm registry.

## profile

- [REQ-2940](profile.md#req-2940): The harness MUST NOT look for a profile above the repository root.
- [REQ-2942](profile.md#req-2942): The harness MUST ignore a profile key it does not know and report that key.
- [REQ-2944](profile.md#req-2944): The shared profile and the personal profile MUST be separate files, the shared one committed.
- [REQ-2946](profile.md#req-2946): The harness MUST report a machine-specific tool path in a personal profile as a symptom and not accept it.
- [REQ-2948](profile.md#req-2948): The harness MUST tell an absent profile, an unparseable profile and a profile with unknown keys apart.
- [REQ-2950](profile.md#req-2950): The profile MUST NOT carry what the ecosystem already declares, what the platform owns, prose, or anything detection can answer.
- [REQ-2952](profile.md#req-2952): A check over a vocabulary the repository declares MUST validate against that declaration, not against a list built into the tool.
- [REQ-3080](profile.md#req-3080): The harness MUST answer whether the repository can be worked on as a question separate from where the work stands.
- [REQ-3084](profile.md#req-3084): The harness MUST name a finding that depends on the machine it runs on as machine-dependent.
- [REQ-3086](profile.md#req-3086): The diagnostic command MUST repair nothing and write nothing, a cache included.
- [REQ-3090](profile.md#req-3090): The harness MUST report which packs matched which markers, so a wrong detection is visible before it shows up as a wrong command.
- [REQ-3800](profile.md#req-3800): The profile's format MUST permit comments.
- [REQ-3802](profile.md#req-3802): The harness MUST exclude the personal profile from version control when it creates the personal profile.
- [REQ-3804](profile.md#req-3804): When the profile can't be parsed, the harness MUST leave every stage unresolved, without falling back to detection.

## prompt-format

- [REQ-1050](prompt-format.md#req-1050): The harness MUST NOT place material in permanently loaded context beyond what is needed to decide whether a capability is relevant.
- [REQ-1052](prompt-format.md#req-1052): Material needed only once a capability has been chosen MUST load at that point and not before.
- [REQ-1054](prompt-format.md#req-1054): Material needed only in an unusual case MUST load only in that case, and never be carried by material that is always loaded.
- [REQ-1060](prompt-format.md#req-1060): The always-loaded description of a unit MUST fit the platform's cap of 1536 characters.
- [REQ-1062](prompt-format.md#req-1062): A unit's always-loaded description MUST state when to load the unit, not summarise what it contains, because the model routes on it.
- [REQ-1064](prompt-format.md#req-1064): The obligations of a unit MUST appear within the first 5,000 tokens of its body, because that is the part the platform restores after compaction.
- [REQ-1066](prompt-format.md#req-1066): Where material can be truncated, its obligations MUST precede its explanations, so that what survives truncation is what has to be obeyed.
- [REQ-1068](prompt-format.md#req-1068): A capability MUST be expressed as one unit of loadable material, not several overlapping ones, so invoking it loads one body and not four.
- [REQ-1070](prompt-format.md#req-1070): Each unit MUST belong to exactly one discipline, so material spanning two disciplines is split into two units.
- [REQ-1076](prompt-format.md#req-1076): A rule MUST carry its reason beside it only where the rule is counter-intuitive or the model's default behaviour is the wrong one, and leave every other reason to material loaded on demand.
- [REQ-1110](prompt-format.md#req-1110): Every unit of loadable material MUST carry machine-readable metadata stating what it is for and when to load it.
- [REQ-1111](prompt-format.md#req-1111): The harness MUST have one kind of loadable unit, keeping any distinction between a command and a skill as a convention inside it and not as a second mechanism.
- [REQ-1112](prompt-format.md#req-1112): The harness MUST use one fixed and documented structural vocabulary across all its loadable material.
- [REQ-1115](prompt-format.md#req-1115): Loadable material MUST be written in the form it should produce.
- [REQ-1116](prompt-format.md#req-1116): Loadable material MUST use structure where it mixes kinds of content, such as obligations, procedure, examples and failures.
- [REQ-1118](prompt-format.md#req-1118): Loadable material that is one instruction after another MUST NOT use structure as decoration.
- [REQ-1120](prompt-format.md#req-1120): Obligations in loadable material MUST be structurally distinguishable from explanation and example, so a program can extract and check what must be obeyed.
- [REQ-1122](prompt-format.md#req-1122): Material describing a procedure MUST state that procedure's stopping point explicitly.
- [REQ-1124](prompt-format.md#req-1124): Loadable material MUST name its supporting files and say when each is worth reading.
- [REQ-1126](prompt-format.md#req-1126): Where material teaches a judgement and not a procedure, it MUST show the failing case beside the correct one.
- [REQ-1128](prompt-format.md#req-1128): The format of loadable material MUST be uniform enough across units that a single check can audit any of them for the obligations it carries.
- [REQ-1130](prompt-format.md#req-1130): A prompt the harness ships MUST mark its parts with XML tags throughout, never with Markdown headings as its skeleton.
- [REQ-1132](prompt-format.md#req-1132): Text from outside the harness that a prompt carries, such as a text under review, a pasted document or a tool's output, MUST sit inside tags the prompt declares as data.
- [REQ-1134](prompt-format.md#req-1134): A unit's description MUST be written in the third person.
- [REQ-1136](prompt-format.md#req-1136): A prompt MUST state what to do and show the wanted form in a positive example, not only name what to avoid.
- [REQ-1138](prompt-format.md#req-1138): A prompt the harness ships MUST NOT carry an instruction whose removal leaves the measured result unchanged on the models the prompt serves.
- [REQ-1142](prompt-format.md#req-1142): A unit's loadable material MUST be divided into a core that every use of the unit needs and supporting files loaded only for the work that needs them.
- [REQ-1144](prompt-format.md#req-1144): The description of a unit that has to be in context before the model acts MUST open with a sentence saying what the unit is, then state in the third person, with MUST, that the unit is loaded before the work it governs.
- [REQ-1146](prompt-format.md#req-1146): The description of a unit that has to be in context before the model acts MUST name each verb a request uses for the work the unit governs, and no work the unit does not govern.
- [REQ-1148](prompt-format.md#req-1148): The description of a unit that has to be in context before the model acts MUST say that the unit MUST NOT be skipped however short or simple the work looks.
- [REQ-2682](prompt-format.md#req-2682): A unit that applies only to one language or one directory MUST declare the paths it applies to.
- [REQ-2684](prompt-format.md#req-2684): A unit whose work is a long read ending in a short answer MUST run in a forked context, so the reading stays out of the context that continues.
- [REQ-2686](prompt-format.md#req-2686): Material injected at load time MUST be cheap and certain, and run no stage.
- [REQ-2688](prompt-format.md#req-2688): A unit MUST address its supporting files through the platform's own directory variable, not by a fixed path, so it works wherever it was installed.
- [REQ-2690](prompt-format.md#req-2690): Every command the harness ships MUST be namespaced.
- [REQ-2692](prompt-format.md#req-2692): The harness MUST propose the permissions its units need and leave the repository to declare them.
- [REQ-2696](prompt-format.md#req-2696): Instruction that applies only to certain files MUST be carried by a path-scoped rule, not by always-loaded material.
- [REQ-2698](prompt-format.md#req-2698): The harness MUST NOT count splitting always-loaded material into imported files as a saving.
- [REQ-2700](prompt-format.md#req-2700): The harness MUST NOT load a unit because it might be relevant.
- [REQ-2702](prompt-format.md#req-2702): An obligation MUST NOT be placed in a file that is read at the model's discretion.
- [REQ-2704](prompt-format.md#req-2704): Mutually exclusive branches of an instruction MUST be placed in separate files, or both load whenever either is needed.
- [REQ-2706](prompt-format.md#req-2706): A script MUST state whether it is to be run or to be read.
- [REQ-2708](prompt-format.md#req-2708): Instructions MUST be written in the vocabulary of the work they govern.
- [REQ-2748](prompt-format.md#req-2748): The harness MUST NOT state or read a size budget for a unit of loadable material.
- [REQ-2750](prompt-format.md#req-2750): A change that moves explanation out of always-loaded material MUST be reviewed against the behaviour the material produces, not asserted safe.
- [REQ-4900](prompt-format.md#req-4900): A unit with side effects MUST be invocable only by a person, except the driver, which the model invokes.
- [REQ-4902](prompt-format.md#req-4902): Where the platform offers a way to hide a unit from a person, a unit that is knowledge and not an action MUST NOT be invocable by a person.
- [REQ-4904](prompt-format.md#req-4904): Where the harness assembles a prompt itself, the opening and closing tags around text from outside the harness MUST carry one identifier generated for that call.
- [REQ-4906](prompt-format.md#req-4906): Material injected at load time MUST NOT carry anything a unit depends on.
- [REQ-4908](prompt-format.md#req-4908): A script that is to be run MUST NOT have a prose summary beside it.

## prose-and-comments

- [REQ-0990](prose-and-comments.md#req-0990): The harness MUST hold one writing standard on everything it produces, including artifacts, prompts, code comments, commit messages, review findings and its replies.
- [REQ-0991](prose-and-comments.md#req-0991): A sentence the harness writes MUST name the actor and use the verb.
- [REQ-0992](prose-and-comments.md#req-0992): The writing standard MUST be available to the model before anything is written, not applied as an editing pass afterwards.
- [REQ-0993](prose-and-comments.md#req-0993): Every document, a draft included, MUST name the reader it is written for.
- [REQ-0994](prose-and-comments.md#req-0994): Every rule the harness states MUST have a stated reason.
- [REQ-0995](prose-and-comments.md#req-0995): Where a repository declares no language, the writing standard MUST be British English.
- [REQ-0996](prose-and-comments.md#req-0996): The harness MUST write in one language across a repository, declarable per repository.
- [REQ-0997](prose-and-comments.md#req-0997): A technical term MUST keep the spelling its own domain uses, even where that spelling differs from the standard.
- [REQ-0998](prose-and-comments.md#req-0998): The writing standard MUST cover the shape of a document as well as its sentences: which sections each document type has, and in which order.
- [REQ-0999](prose-and-comments.md#req-0999): A quotation MUST keep the wording and the spelling its author used.
- [REQ-1000](prose-and-comments.md#req-1000): The writing standard MUST be replaceable per repository by a standard that replaces it whole and is never merged with the default.
- [REQ-1012](prose-and-comments.md#req-1012): The harness MUST NOT write a code comment, other than a licence header or the documentation of a publicly reachable declaration, unless the code can't be made to explain itself, so it never writes a comment restating what the code says.
- [REQ-1013](prose-and-comments.md#req-1013): Where a name can carry the meaning, the harness MUST improve the name in place of adding a comment, unless the name is an interface others depend on.
- [REQ-1024](prose-and-comments.md#req-1024): The harness MUST NOT leave commented-out code.
- [REQ-1026](prose-and-comments.md#req-1026): The harness MUST NOT write a marker for later work without an issue or a record carrying that work.
- [REQ-3182](prose-and-comments.md#req-3182): The harness MUST check every text it produces against the writing standard before publishing it, and report what the check found in place of publishing.
- [REQ-3183](prose-and-comments.md#req-3183): Where the gate blocks a text, it MUST quote the span that breaks the rule.
- [REQ-3184](prose-and-comments.md#req-3184): The writing standard MUST be held by a model reviewing the text line by line before it is published.
- [REQ-3188](prose-and-comments.md#req-3188): The writing standard MUST produce prose that carries its content in the fewest tokens that content allows, without losing any content to become shorter.
- [REQ-3740](prose-and-comments.md#req-3740): The gate MUST settle each rule that names its defect as a phrase from a closed list, a construct of Markdown syntax or an argument of the publishing command with a program that makes no model call for it.
- [REQ-3742](prose-and-comments.md#req-3742): The gate MUST judge with a model only the rules of the writing standard its unit lists by name, in a list that changes only by a decision of its own.
- [REQ-3744](prose-and-comments.md#req-3744): The gate MUST block on a judged finding only where two independent judgements of the same text name the same rule and the same span.
- [REQ-3748](prose-and-comments.md#req-3748): Where the judge can't be started, can't be reached, runs out of time or answers outside the schema the gate asks for, the gate MUST let the publish through with a report that the judged rules weren't checked.
- [REQ-3750](prose-and-comments.md#req-3750): The model call the gate makes MUST run with no hook, plugin, skill, MCP server, project instruction or tool loaded.
- [REQ-3752](prose-and-comments.md#req-3752): Before a release ships a judged rule, a run by hand MUST show the gate passing each of the four texts it once blocked wrongly, which its tests carry, in three runs of three, and blocking one text per judged rule that breaks it in three runs of three, with no run in CI.
- [REQ-3756](prose-and-comments.md#req-3756): A check of the writing standard MUST NOT apply to a quotation.
- [REQ-3758](prose-and-comments.md#req-3758): Where the gate blocks a text, it MUST quote only a span that a program has confirmed occurs verbatim in the command as written, before the shell expands or unescapes it.
- [REQ-3760](prose-and-comments.md#req-3760): The model reviewing a text against the writing standard MUST report what it found and every edit it makes to the text.

## public-repository

- [REQ-2194](public-repository.md#req-2194): The harness MUST be able to report which of a repository's branch protections are in force and which are absent.
- [REQ-2196](public-repository.md#req-2196): A workflow the harness writes MUST take a read-only token at the top level and declare write access only on the job that needs it.
- [REQ-2198](public-repository.md#req-2198): A workflow the harness writes MUST NOT check out untrusted code under a trigger that runs with write access.
- [REQ-2200](public-repository.md#req-2200): A workflow the harness writes MUST NOT let a value it doesn't control reach anything executable.
- [REQ-2202](public-repository.md#req-2202): Where the harness reviewed its own work, it MUST report the change as unreviewed by a human and not count its own pass as a review.
- [REQ-2210](public-repository.md#req-2210): Every commit reaching the trunk MUST leave it building with its checks passing.
- [REQ-2214](public-repository.md#req-2214): A public repository MUST carry the files a newcomer needs before they can contribute: how to contribute, how to report a vulnerability, what behaviour is expected, who owns what, and templates for an issue and a change.
- [REQ-2216](public-repository.md#req-2216): Each file a newcomer needs before contributing MUST be placed where the platform looks for it, not where it reads well.
- [REQ-2218](public-repository.md#req-2218): A released artifact MUST carry a record of what it was built from that a consumer can verify without trusting the publisher.
- [REQ-5100](public-repository.md#req-5100): A workflow under `.github/workflows/` MUST NOT run a model call, name a model credential or run the measurement of a prompt.

## quality-attributes

- [REQ-1720](quality-attributes.md#req-1720): Every step MUST be idempotent: invoked a second time with no change in between, it produces the same artifact state and says that nothing moved.
- [REQ-1722](quality-attributes.md#req-1722): An interrupted step MUST leave the repository in a state a person can read and resume from, with no artifact half-written.
- [REQ-1726](quality-attributes.md#req-1726): A failure in an optional unit MUST degrade that unit's capability alone, leaving every step able to complete.
- [REQ-1728](quality-attributes.md#req-1728): A command declared read-only MUST write nothing, status fields included, so that it is safe to run at any point in the chain.
- [REQ-1730](quality-attributes.md#req-1730): The harness MUST be able to state where the work stands from the artifacts alone, without a session, a cache or a conversation.
- [REQ-1732](quality-attributes.md#req-1732): The harness MUST be able to name the artifact or the command it ran that each claim it makes about the project traces to.
- [REQ-1734](quality-attributes.md#req-1734): The harness MUST distinguish, in every report, what it verified from what it assumed.
- [REQ-1736](quality-attributes.md#req-1736): The harness MUST declare the minimum version of the agent platform each unit requires.
- [REQ-1738](quality-attributes.md#req-1738): On a platform older than a unit declares, the harness MUST fail with a diagnostic, never behaving unpredictably.
- [REQ-1740](quality-attributes.md#req-1740): The harness MUST NOT depend on an undocumented behaviour of the platform.
- [REQ-1742](quality-attributes.md#req-1742): Where the harness depends on a documented platform behaviour, it MUST record where that behaviour is documented.
- [REQ-1744](quality-attributes.md#req-1744): An artifact written by one version of the harness MUST stay readable by every later version.
- [REQ-1746](quality-attributes.md#req-1746): A change to an artifact format MUST come with a migration.
- [REQ-1748](quality-attributes.md#req-1748): A repository MUST reach a working state with the kernel installed and nothing else configured.
- [REQ-1750](quality-attributes.md#req-1750): A person MUST be able to learn what a unit does from its description alone, without loading its body.
- [REQ-1752](quality-attributes.md#req-1752): The artifacts MUST render correctly on a code host and in an editor with no plugin installed, using no embedded markup the format doesn't define, no directives and no custom syntax.
- [REQ-1754](quality-attributes.md#req-1754): Every check the harness ships MUST run locally by the same command that runs it in continuous integration.
- [REQ-1756](quality-attributes.md#req-1756): A check MUST match the defect itself, never a word that can also appear innocently.
- [REQ-1758](quality-attributes.md#req-1758): The harness's own checks MUST be assessed for whether each would fail if the requirement it names were violated.
- [REQ-1762](quality-attributes.md#req-1762): Every external tool the harness expects MUST be installable through the project's declared toolchain manager, never assumed present on the machine.
- [REQ-1764](quality-attributes.md#req-1764): The harness MUST be able to say which subordinate agent produced which artifact and under what brief.
- [REQ-1766](quality-attributes.md#req-1766): Any spend the harness can incur without a person present MUST be bounded before it starts.
- [REQ-2776](quality-attributes.md#req-2776): A budget MUST cover the paths where a person is waiting.
- [REQ-2778](quality-attributes.md#req-2778): A budget MUST NOT be set at perfection.
- [REQ-2780](quality-attributes.md#req-2780): A budget MUST be expressed with slack, not as an absolute, so that approaching it is an input to a decision as well as a pass or a failure.
- [REQ-2782](quality-attributes.md#req-2782): A design MUST distinguish a budget it chose from a limit imposed on it.
- [REQ-2800](quality-attributes.md#req-2800): A `paw` invocation on a tree the tool has already read MUST complete within a second, reading only what changed since the last call.

## record-sources

- [REQ-5700](record-sources.md#req-5700): A repository MUST be able to declare, for each record kind, whether the kind is in use.
- [REQ-5702](record-sources.md#req-5702): A repository MUST be able to declare, for each record kind, where the kind's artifacts come from: files in this repository, files in another repository, Jira, Confluence or GitHub.
- [REQ-5704](record-sources.md#req-5704): A repository that declares nothing about its record kinds MUST get exactly the record the layout describes.
- [REQ-5706](record-sources.md#req-5706): When a step's input kind is not in use, the step MUST refuse and name the declaration that would make it run.
- [REQ-5708](record-sources.md#req-5708): When a check can't run because a kind is not in use or comes from a source that can't support it, the harness MUST report the check as unavailable, never as passed.
- [REQ-5710](record-sources.md#req-5710): The harness MUST refuse a declaration that takes the decision kind out of use while design or a later step is in use.
- [REQ-5712](record-sources.md#req-5712): When a decision relies on an artifact from a tracker, the harness MUST record the revision of the tracker artifact the decision relied on.
- [REQ-5714](record-sources.md#req-5714): When a tracker artifact a decision relied on changes after the decision's approval, the harness MUST report the change.
- [REQ-5716](record-sources.md#req-5716): A gate MUST be able to run with no network for every kind whose source is a tracker.
- [REQ-5718](record-sources.md#req-5718): An identifier from a source other than this repository's files MUST carry its source in its spelling.
- [REQ-5720](record-sources.md#req-5720): `paw show` MUST resolve an identifier from any declared source.
- [REQ-5722](record-sources.md#req-5722): Identifiers of one kind MUST stay unique across every folder and every source of one record.
- [REQ-5724](record-sources.md#req-5724): A repository MUST be able to keep a kind's files in folders split by area inside the kind's directory.
- [REQ-5726](record-sources.md#req-5726): A repository MUST be able to declare the directory that holds each kind's files.
- [REQ-5728](record-sources.md#req-5728): A kind taken from another repository MUST be read at a revision the repository declares.
- [REQ-5730](record-sources.md#req-5730): Every step, check and skill MUST read the record's kinds and sources through `paw`, never from the profile itself.
- [REQ-5732](record-sources.md#req-5732): A change to a repository's declared sources MUST move every artifact it affects, with a mapping that names each artifact's outcome.
- [REQ-5734](record-sources.md#req-5734): A kind the method writes MUST NOT be declared on a source that can't create an artifact, update it, keep its metadata and name each of its versions.
- [REQ-5736](record-sources.md#req-5736): When requirements come from a tracker, the harness MUST group them by topic from a field the repository declares.
- [REQ-5738](record-sources.md#req-5738): A repository MUST be able to keep any kind, or every kind, in its own files and mirror it to a tracker, GitHub included, with the mirror declared separately from the source.
- [REQ-5742](record-sources.md#req-5742): When a repository declares a tracker as a kind's source, the harness MUST accept any artifact of that tracker the declaration selects as an artifact of that kind, whatever its shape.
- [REQ-5744](record-sources.md#req-5744): A repository MUST be able to declare Confluence as the source of every record kind, research and decisions included.
- [REQ-5748](record-sources.md#req-5748): Where a repository mirrors a decision or a defect to a tracker, the harness MUST give each decision or defect exactly one issue.
- [REQ-5750](record-sources.md#req-5750): A repository MUST be able to keep requirements in tracker issues of a type other than the type its decisions and defects use.
- [REQ-5752](record-sources.md#req-5752): A repository MUST be able to map each record kind onto an issue type, a page type or a template that its Jira or Confluence site already has configured.
- [REQ-5754](record-sources.md#req-5754): A repository MUST be able to declare, for each record kind, its source, its folders, its sync target and its tracker type independently of every other kind.

## record-storage

- [REQ-4602](record-storage.md#req-4602): A command that writes a record MUST change only the lines it owns, leaving a result that passes `paw check` without the command's help.
- [REQ-5400](record-storage.md#req-5400): The record MUST hold the requirements of one area together in one file, each requirement keeping its own identifier.
- [REQ-5402](record-storage.md#req-5402): The record MUST resolve a requirement's identifier to its own statement alone, in a file holding several requirements.
- [REQ-5404](record-storage.md#req-5404): When an approved requirement changes in a file holding several, the frozen check MUST name the changed requirement alone, by its identifier.
- [REQ-5406](record-storage.md#req-5406): The generated requirement index MUST grow with the statements it lists, and never with the longest of them.
- [REQ-5408](record-storage.md#req-5408): The record MUST let one requirement replace several, naming each requirement it replaces.
- [REQ-5410](record-storage.md#req-5410): Every listing of a decision's or a defect's state outside the record's own file MUST be generated from the record's file.
- [REQ-5412](record-storage.md#req-5412): `paw upgrade` MUST move every requirement held one to a file into its topic's grouped file, keeping its identifier, its fields and its text.
- [REQ-5414](record-storage.md#req-5414): The rule that a requirement names what it rests on MUST apply only to a draft requirement, so a requirement approved before the rule keeps the rules it was approved under.
- [REQ-5416](record-storage.md#req-5416): A kind with no artifact in the record MUST need no index.

## reporting

- [REQ-0930](reporting.md#req-0930): The harness MUST impose one shape on every reply it makes to a person, unconditionally, with no plugin, skill or step exempt from it.
- [REQ-0931](reporting.md#req-0931): Every rule of reply shape MUST ship with the conditions under which it yields.
- [REQ-0932](reporting.md#req-0932): The kernel MUST carry the reply shape, so that a repository installing any part of the harness receives it.
- [REQ-0933](reporting.md#req-0933): Before sending, the harness MUST check that a reader of only the first line and the last line knows what just happened and what to do next.
- [REQ-0934](reporting.md#req-0934): A reply MUST lead with the action, the command, the path or the line, with any prose after it.
- [REQ-0936](reporting.md#req-0936): A reply reporting progress MUST state which step of how many, what is pending and what is unresolved, computed from the artifacts and not recalled.
- [REQ-0938](reporting.md#req-0938): A reply reporting a failure MUST give its cause, its location and its fix.
- [REQ-0940](reporting.md#req-0940): A reply reporting a failure MUST NOT precede it with an expression of dismay.
- [REQ-0942](reporting.md#req-0942): Where a step stops, the reply MUST name the command that resumes it.
- [REQ-0944](reporting.md#req-0944): A reply MUST NOT open by announcing what it is about to do.
- [REQ-0946](reporting.md#req-0946): A reply MUST NOT close by recapping what it just did.
- [REQ-0948](reporting.md#req-0948): A reply MUST NOT close with an offer of further help.
- [REQ-0950](reporting.md#req-0950): The harness MUST NOT drop a stage from a verification report, a finding from a review, a question from a gap list or a hedge that carries real uncertainty, even where a rule of reply shape would delete it.
- [REQ-0954](reporting.md#req-0954): A subordinate agent's prompt MUST carry the reply shape itself, because a shape declared for the main conversation doesn't reach a subordinate agent.
- [REQ-2774](reporting.md#req-2774): The harness MUST keep its not-working states distinct and named, as failed, interrupted, unresolved with its kind, such as untrusted, and in a pack's report tool absent, tool broken, unreachable and skipped, because each calls for a different action.

## routing

- [REQ-0330](routing.md#req-0330): The harness MUST classify a change before work on it starts.
- [REQ-0332](routing.md#req-0332): The harness MUST report the class it chose for a change and the reason it chose it.
- [REQ-0334](routing.md#req-0334): The classification MUST include at least a class requiring no artifacts, a class requiring a reduced set and a class requiring the full method.
- [REQ-0336](routing.md#req-0336): A person MUST be able to override the classification in one instruction, in either direction.
- [REQ-0338](routing.md#req-0338): Where the evidence is ambiguous, the classification MUST favour the more expensive route.
- [REQ-0340](routing.md#req-0340): Where the harness classified a change on ambiguous evidence, it MUST say so.
- [REQ-0342](routing.md#req-0342): The harness MUST classify a change on the request and the repository together, not on keywords in the request.
- [REQ-0344](routing.md#req-0344): The classification MUST be able to conclude that a request is several separate changes.
- [REQ-0346](routing.md#req-0346): The classification MUST NOT write an artifact.

## runners

- [REQ-2460](runners.md#req-2460): Where a runner emits a machine-readable list of its tasks, the harness MUST enumerate the tasks through that output and never by reading the runner's configuration files.
- [REQ-2462](runners.md#req-2462): The harness MUST parse a runner's enumeration defensively, reporting an unrecognised shape as unresolved and never as an empty task list.
- [REQ-2464](runners.md#req-2464): The harness MUST report an enumerated task list as resolved, and never as declared.
- [REQ-2465](runners.md#req-2465): The harness MUST name every task that comes from outside the repository.
- [REQ-2466](runners.md#req-2466): The harness MUST NOT grant trust to a repository's configuration.
- [REQ-2467](runners.md#req-2467): The harness MUST report an untrusted configuration as untrusted, and never as one that declares nothing.
- [REQ-2468](runners.md#req-2468): Where a runner skips a task as fresh or already satisfied, the harness MUST report the task as skipped, never as passed, and never cite it as evidence.
- [REQ-2470](runners.md#req-2470): Where a runner can skip work as up to date, the harness MUST report which freshness method decided it.
- [REQ-2472](runners.md#req-2472): Where enumerating a runner's tasks can execute the repository's code, the harness MUST prefer a static read for detection.
- [REQ-2473](runners.md#req-2473): Where enumeration executed the repository's code, the harness MUST state that it did.
- [REQ-2474](runners.md#req-2474): A stage MUST bind only to a task whose name matches exactly, and report unresolved otherwise.
- [REQ-2476](runners.md#req-2476): Where a task declares required arguments, the harness MUST read them from the enumeration, and never discover them by invoking the task and failing.
- [REQ-2478](runners.md#req-2478): The harness MUST NOT run a task marked as requiring confirmation on a route with no person.
- [REQ-2479](runners.md#req-2479): The harness MUST NOT bind a stage to a task its author marked private.
- [REQ-2480](runners.md#req-2480): Where a task is configured to ignore an error or to suppress its failure message, the harness MUST report that a stage bound to the task can't report the failure it was told to hide.
- [REQ-2482](runners.md#req-2482): Where a runner declares the toolchain versions a repository pins, the harness MUST report those versions, so the language packs don't detect what is already declared.
- [REQ-2484](runners.md#req-2484): Scripts declared in a package manager's manifest MUST be read only by the language pack that owns the manifest, and never also as a runner's tasks.
- [REQ-2486](runners.md#req-2486): The harness MUST report an include that brings tasks from outside the repository before those tasks are used.
- [REQ-2487](runners.md#req-2487): The harness MUST NOT author an include that brings tasks from outside the repository.
- [REQ-2488](runners.md#req-2488): The harness MUST surface a warning that a remote source's checksum changed as a supply-chain event, and never as a difference in the work.
- [REQ-2490](runners.md#req-2490): The harness MUST name the files and settings a runner loads the environment from, without reading their contents.
- [REQ-2492](runners.md#req-2492): The harness MUST NOT infer what a task does, or the order its steps run in, from the task's body or its declared dependencies.
- [REQ-2494](runners.md#req-2494): Where a runner's task can be shadowed by a file of the same name, the harness MUST report a task that isn't protected against it as unreliable.
- [REQ-2496](runners.md#req-2496): The harness MUST report the runner's version.
- [REQ-2498](runners.md#req-2498): The harness MUST NOT attribute interleaved output or a summarising exit status to one task where the run was parallel without output synchronisation or continued past its first failure.
- [REQ-2500](runners.md#req-2500): Where a configuration outside the repository replaces a task the repository declares, the harness MUST report the replacement.
- [REQ-2502](runners.md#req-2502): Where the harness changes a declared tool version, it MUST update the lock recording the resolved version in the same change.
- [REQ-2504](runners.md#req-2504): The harness MUST NOT write an uncommitted configuration file that belongs to the user and not to the repository.
- [REQ-2506](runners.md#req-2506): Where a runner disables the idiomatic version files a language otherwise uses, the harness MUST report such a file as possibly inert, and never as the version in force.
- [REQ-2508](runners.md#req-2508): Where a task declares inputs it requires, the harness MUST check them before invoking the task, and report a missing one as a missing input, never as a failure of the code.
- [REQ-2510](runners.md#req-2510): The harness MUST NOT treat a runner's output-masking feature as protection for secret material.
- [REQ-2512](runners.md#req-2512): The harness MUST report a failure on a feature the installed runner's version predates as an environment failure, never as a defect in the repository.

## safety

- [REQ-1420](safety.md#req-1420): The harness MUST require confirmation before an action that is hard to reverse or visible outside the repository.
- [REQ-1422](safety.md#req-1422): Confirmation for one hard-to-reverse or externally visible action MUST NOT carry over to another.
- [REQ-1424](safety.md#req-1424): The harness MUST NOT read, print or transmit a repository's secret material, or place it in an artifact.
- [REQ-1426](safety.md#req-1426): An automatic check the harness installs MUST fail with a diagnostic when its tool is absent, never skipping silently.
- [REQ-1429](safety.md#req-1429): The harness MUST NOT modify a file outside the repository, except its own run state and the record at the location the repository declares.
- [REQ-1430](safety.md#req-1430): The permissions the harness requests MUST be the narrowest that let its steps run.
- [REQ-1432](safety.md#req-1432): Each permission the harness requests MUST be traceable to a step that needs it.
- [REQ-2710](safety.md#req-2710): A rule that has to hold MUST be layered: a hook enforces it, the gate checks it and the instruction explains it.
- [REQ-2712](safety.md#req-2712): A design MUST NOT be safe only because a hook blocks something.
- [REQ-2714](safety.md#req-2714): The harness MUST treat a hook's silence or crash as abstention, and only a hook that says explicitly that it blocks as a block.
- [REQ-2716](safety.md#req-2716): A hook that blocks MUST do a constant, small amount of work, leaving an expensive check to run elsewhere while the hook denies by default.
- [REQ-2718](safety.md#req-2718): The harness MUST NOT rewrite a tool's input from a hook.
- [REQ-2720](safety.md#req-2720): A hook the harness ships MUST NOT answer that a call is allowed.
- [REQ-2722](safety.md#req-2722): A hook MUST ask a person through the platform's own way of asking, never by prompting, because it has no controlling terminal.
- [REQ-2724](safety.md#req-2724): A hook MUST NOT log its input.
- [REQ-2726](safety.md#req-2726): The hooks the harness installs MUST be few and declared, each explicable in one sentence.
- [REQ-2727](safety.md#req-2727): A hook the harness installs MUST NOT reach the network.
- [REQ-2728](safety.md#req-2728): The harness MUST advance its revision counter after a failed tool use as well as a successful one, because a command that failed can still have changed the tree.
- [REQ-2730](safety.md#req-2730): A pending gate MUST be reported through an event whose output reaches the model, not by relying on a state file being read.
- [REQ-2784](safety.md#req-2784): A threat model MUST consider accident by a legitimate insider before external attackers.
- [REQ-2786](safety.md#req-2786): A threat model MUST work through a published taxonomy, mapping each category to the control that answers it.
- [REQ-2788](safety.md#req-2788): A threat model MUST identify where data changes trust level, because that is where the interesting threats are.
- [REQ-2790](safety.md#req-2790): A threat model MUST rank threats qualitatively from likelihood and impact, giving none a numeric score.
- [REQ-2792](safety.md#req-2792): The harness MUST treat itself as the most probable accident in its own threat model, because it acts on repositories it has just met.
- [REQ-2798](safety.md#req-2798): A blocking hook that asks a judge MUST NOT fire its judge where the command it guards publishes no text, so its matchers stay limited to the command shapes that publish.

## scope

- [REQ-2330](scope.md#req-2330): The harness MUST declare the set of languages and tools it supports.
- [REQ-2332](scope.md#req-2332): The harness MUST resolve the five verification stages for Rust, detected from Cargo.
- [REQ-2334](scope.md#req-2334): The harness MUST resolve the five verification stages for Go, detected from a Go module.
- [REQ-2336](scope.md#req-2336): The harness MUST resolve the five verification stages for Python, detected from a Python project.
- [REQ-2338](scope.md#req-2338): The harness MUST resolve the five verification stages for TypeScript and JavaScript, detected from a Node package.
- [REQ-2340](scope.md#req-2340): The harness MUST resolve the five verification stages for C#, detected from a .NET solution or project.
- [REQ-2342](scope.md#req-2342): The harness MUST resolve the five verification stages for Lua, detected from a Lua rockspec or language-server configuration.
- [REQ-2344](scope.md#req-2344): The harness MUST resolve the five verification stages for Neovim plugins, detected from a Lua plugin laid out for Neovim.
- [REQ-2346](scope.md#req-2346): The harness MUST resolve the five verification stages for Godot and GDScript, detected from a Godot project.
- [REQ-2348](scope.md#req-2348): The harness MUST resolve the five verification stages for Starlark, detected from a Bazel or Buck workspace.
- [REQ-2350](scope.md#req-2350): The harness MUST resolve the five verification stages for Scheme, detected from a Scheme project.
- [REQ-2352](scope.md#req-2352): The harness MUST resolve the five verification stages for Markdown, detected from a corpus of Markdown.
- [REQ-2358](scope.md#req-2358): The harness MUST be able to work with the code host the repository uses, creating, linking and reading back the work items the record projects onto.
- [REQ-2362](scope.md#req-2362): The harness MUST be able to work with a repository packer, packing the repository for a model without reading its secret material.
- [REQ-2364](scope.md#req-2364): The harness MUST be able to work with a worktree manager, working on several branches at once without switching one checkout.
- [REQ-2366](scope.md#req-2366): The harness MUST be able to work with a document query tool, querying the corpus without loading it.

## shared-binary

- [REQ-4500](shared-binary.md#req-4500): The core unit MUST ship, in its Claude Code plugin and in its Pi package, the one build of the native tool for every platform the harness supports, with every unit's program in it.
- [REQ-4502](shared-binary.md#req-4502): A unit that runs a program of the native tool MUST declare the core unit under `dependencies` in its manifest as the only unit it depends on.
- [REQ-4504](shared-binary.md#req-4504): A unit's launcher MUST find the shared binary through a path the platform documents.
- [REQ-4506](shared-binary.md#req-4506): A unit whose launcher finds no shared binary MUST report each of its checks as unresolved, naming the core unit as what would supply the binary.
- [REQ-4508](shared-binary.md#req-4508): Each unit MUST release on its own tag and its own version number, independently of every other unit.
- [REQ-4510](shared-binary.md#req-4510): A unit's launcher MUST resolve its binary's path once per machine and reuse that resolution, never probing the machine again or walking the core unit's data directory on each guarded call.
- [REQ-5200](shared-binary.md#req-5200): Where a launcher can't resolve a binary for an install whose marketplace source ships none, its diagnostic MUST name that cause and the address of the marketplace that does.

## source-control

- [REQ-1290](source-control.md#req-1290): The harness MUST follow the commit message convention the repository declares.
- [REQ-1292](source-control.md#req-1292): The harness MUST NOT commit directly to a protected branch.
- [REQ-1294](source-control.md#req-1294): The harness MUST NOT place attribution to itself, to the agent or to any vendor in a commit message, pull request text, a review comment, issue text, a tag annotation or release notes, whatever the surrounding tooling does by default.
- [REQ-1295](source-control.md#req-1295): A mechanical check over the text the harness produces MUST enforce the attribution ban before that text is committed or filed.
- [REQ-1298](source-control.md#req-1298): The harness MUST NOT merge, tag, release or publish without explicit instruction.
- [REQ-1300](source-control.md#req-1300): The harness MUST detect the version control system a repository uses and work through its commands, never assuming the default one.
- [REQ-1302](source-control.md#req-1302): A commit subject MUST state what changed in the imperative.
- [REQ-1304](source-control.md#req-1304): A commit body MUST say why the change was made.
- [REQ-1306](source-control.md#req-1306): The work of a record MUST reach the trunk as one squashed commit of its pull request.
- [REQ-1308](source-control.md#req-1308): The commit convention MUST declare which trailers a commit carries.
- [REQ-1310](source-control.md#req-1310): The harness MUST write every trailer the commit convention declares.
- [REQ-1312](source-control.md#req-1312): Where a repository requires a developer certificate of origin, the harness MUST write the sign-off trailer naming the human author, in addition to the signature where the repository also asks for one.
- [REQ-1314](source-control.md#req-1314): The harness MUST check its own message against the commit convention and its declared trailers before committing, and report a violation without committing.
- [REQ-1316](source-control.md#req-1316): Where a repository declares its tasks through a runner, the harness MUST invoke work through those declared tasks and not through the underlying commands.
- [REQ-1318](source-control.md#req-1318): The commit convention MUST state what each type means for a release.
- [REQ-1320](source-control.md#req-1320): Every commit the harness makes MUST be cryptographically signed.
- [REQ-1322](source-control.md#req-1322): A repository MUST name the keys whose signatures it accepts, so that someone who clones it can verify a signature with nothing else.
- [REQ-1326](source-control.md#req-1326): Where signing is configured and a commit can't be signed, the harness MUST NOT commit unsigned, and reports the failure.
- [REQ-1328](source-control.md#req-1328): Work MUST happen on short-lived branches taken from one long-lived trunk, with no parallel long-lived branch kept beside it.
- [REQ-2206](source-control.md#req-2206): The sign-off chain MUST record the route a change actually took, with the first entry naming its author, and not serve as a list of people who approved.
- [REQ-2208](source-control.md#req-2208): The harness MUST NOT write a trailer naming a person without that person's explicit permission, except a trailer that records where something came from.
- [REQ-2212](source-control.md#req-2212): A commit that breaks an interface MUST say so in the commit itself.
- [REQ-2520](source-control.md#req-2520): Where a tool documents one of its output formats as stable, the harness MUST treat only that one as a contract.
- [REQ-2522](source-control.md#req-2522): Where a tool escapes special characters in paths by default, the harness MUST request the unescaped form.
- [REQ-2524](source-control.md#req-2524): Where a tool offers a way to inspect state without taking a lock or refreshing what it stores, the harness MUST use it.
- [REQ-2526](source-control.md#req-2526): The harness MUST invoke source control in a reading environment with prompting, paging, advice and machine-wide configuration disabled, except for work that records authorship, which runs in the user's own environment.
- [REQ-2528](source-control.md#req-2528): On a route with no person, the harness MUST disable interactive prompting so that a missing credential fails and doesn't wait.
- [REQ-2530](source-control.md#req-2530): A signature gate MUST pass only the verdict that means a good signature from a trusted key, reporting a verdict that describes missing local key material as unverifiable and not as unsigned.
- [REQ-2532](source-control.md#req-2532): The harness MUST record the signer, the key and the fingerprint alongside a signature verdict, so the verification can be re-checked later.
- [REQ-2534](source-control.md#req-2534): The harness MUST NOT check out one branch in two working trees, and uses a new branch or a detached checkout for parallel work.
- [REQ-2536](source-control.md#req-2536): The harness MUST NOT treat parallel working trees as separate repositories.
- [REQ-2538](source-control.md#req-2538): The harness MUST mark a working tree it is using in the way that resists reclamation, recording a reason with the mark.
- [REQ-2540](source-control.md#req-2540): The harness MUST NOT write machine-wide or user-wide configuration, and writes only a repository's own configuration and its committed control files.
- [REQ-2542](source-control.md#req-2542): Where a source-control tool has no read-only invocation, the harness MUST inspect through the read-only commands of the tool beneath it.
- [REQ-2544](source-control.md#req-2544): Where an operation is recorded in a log that makes it reversible, the harness MUST state that rather than rely on it silently.
- [REQ-2546](source-control.md#req-2546): Where the source-control tool in use can't do something the repository depends on, the harness MUST report that capability as absent, the checks a repository's hooks carry included, and never assume the two tools are equivalent.
- [REQ-2550](source-control.md#req-2550): Where the tool is configured to drop signatures during ordinary work, the harness MUST report that for a repository that requires signatures.
- [REQ-2552](source-control.md#req-2552): Where a tool provides an identifier that survives a rewrite of the change it names, the harness MUST cite that identifier rather than the one that does not.
- [REQ-2554](source-control.md#req-2554): Where the harness asks a tool for machine-readable output through a template, the template MUST be one the harness stores and owns rather than a string assembled per call.
- [REQ-2816](source-control.md#req-2816): The harness MUST refuse a commit subject that describes the process and not the change.
- [REQ-2818](source-control.md#req-2818): A branch name MUST NOT carry information the code host already stores, such as the author or the date.
- [REQ-2820](source-control.md#req-2820): A branch that has grown past one reviewable change MUST be split and not extended.
- [REQ-2822](source-control.md#req-2822): The harness MUST disclose a force push over a branch that has been reviewed.
- [REQ-2824](source-control.md#req-2824): A proposal's description MUST state what changed in the terms of the requirement it serves, why, and the evidence, rather than leaving the reviewer to derive the intent from the difference.
- [REQ-3176](source-control.md#req-3176): A record MUST cite a change by the pull request that carried it and not by a commit hash, including in a field naming the revision a check ran at.
- [REQ-3192](source-control.md#req-3192): A commit marked as breaking an interface MUST map to a major version in the release it lands in, or to a minor version while the major version is zero.
- [REQ-3198](source-control.md#req-3198): A commit subject MUST stay within the character limit the repository declares.
- [REQ-3218](source-control.md#req-3218): A commit MUST carry a body only where the reason for the change isn't evident from the change itself.
- [REQ-3220](source-control.md#req-3220): A commit body MUST NOT be a transcript of how the work was done.
- [REQ-3222](source-control.md#req-3222): Where a tool documents one of its output formats as stable, the harness MUST read any other format it emits as best effort.

## stacked-changes

- [REQ-1810](stacked-changes.md#req-1810): A decision or defect whose dependency has not merged MUST open its pull request against the dependency's branch rather than against the trunk.
- [REQ-1812](stacked-changes.md#req-1812): A decision or defect with no unmerged dependency MUST open its pull request against the trunk, so that parallel work stays parallel and a stack is never deeper than the dependencies require.
- [REQ-1814](stacked-changes.md#req-1814): The order of a stack MUST be the dependency order the records declare, because a second ordering is a second structure that will disagree with the first.
- [REQ-1816](stacked-changes.md#req-1816): The harness MUST report which layer of a stack is next to merge and why each layer above it cannot merge yet.
- [REQ-1818](stacked-changes.md#req-1818): After any change to a pull request's base, the harness MUST read the base back from the code host rather than assume the change took effect.
- [REQ-1820](stacked-changes.md#req-1820): After any change to a pull request's base, the harness MUST report each required check as not run until it has run against the new base, and never cite a pass against a previous base as evidence for the current one.
- [REQ-1824](stacked-changes.md#req-1824): Where an operation over a stack stops part way, the harness MUST report which branches were updated and which weren't.
- [REQ-1826](stacked-changes.md#req-1826): A conflict raised while restacking MUST stop the operation and be reported, without discarding either side to resolve it.
- [REQ-1828](stacked-changes.md#req-1828): The harness MUST NOT force-push a branch that carries a pull request except with a lease against the revision it last saw.
- [REQ-1830](stacked-changes.md#req-1830): Where a layer of a stack is closed or ejected from a merge queue, the harness MUST report every decision or defect above it as blocked, naming the layer that blocked them.
- [REQ-1832](stacked-changes.md#req-1832): The identity of a decision's or defect's pull request MUST survive the rewriting, splitting or reordering of the change behind it, so that its reviews and discussion are not lost.
- [REQ-1834](stacked-changes.md#req-1834): The harness MUST key the mapping to a pull request by the version control system's stable change identifier where there is one, and by the record's own identifier where there is not, and never by a commit.
- [REQ-1836](stacked-changes.md#req-1836): Where a stack would cross repositories, the harness MUST report that it cannot be built rather than producing a chain that cannot merge.
- [REQ-1838](stacked-changes.md#req-1838): The harness MUST be able to build and maintain a stack by ordinary commands with no stack tooling installed, producing the same bases and the same links that tooling would.
- [REQ-1840](stacked-changes.md#req-1840): The harness MUST NOT stack decisions or defects that are independent of one another, and it says when it declined to, because stacking independent work adds ceremony rather than review capacity.
- [REQ-1842](stacked-changes.md#req-1842): A review of one layer MUST be against that layer's own diff against its base, and MUST NOT be widened to the whole stack.
- [REQ-1844](stacked-changes.md#req-1844): A stacked decision's or defect's pull request MUST merge into the branch it targets rather than into the trunk directly, and reaches the trunk when every layer below it has merged.
- [REQ-1846](stacked-changes.md#req-1846): Where an operation over a stack stops part way, the harness MUST NOT repeat the operation to cover the gap.

## state

- [REQ-0752](state.md#req-0752): Run state MUST be keyed by the path of the working tree it belongs to, with the repository's identity recorded inside the state and not in its location.
- [REQ-0754](state.md#req-0754): The harness MUST report missing or corrupt state as absent, and never assume from it that a step completed.
- [REQ-0756](state.md#req-0756): The harness MUST print run state on demand in a form a person can read.
- [REQ-0758](state.md#req-0758): Concurrent sessions on one repository MUST NOT silently overwrite each other's state.
- [REQ-2958](state.md#req-2958): The harness MUST place a lock or a socket in the platform's runtime directory, which is user-owned and whose contents don't survive a restart.
- [REQ-2960](state.md#req-2960): A person MUST be able to move the state directory.
- [REQ-2962](state.md#req-2962): Run state MUST have a bounded retention.
- [REQ-2964](state.md#req-2964): The state format MUST be either a versioned contract or private and read by nothing else.
- [REQ-2966](state.md#req-2966): The harness MUST write state atomically, through a temporary file renamed into place.
- [REQ-2967](state.md#req-2967): A read-modify-write of state MUST take a lock.
- [REQ-2968](state.md#req-2968): The harness MUST record a step as started before it runs, so that on resume it reports the step as interrupted and doesn't silently retry it.
- [REQ-2969](state.md#req-2969): Interrupted MUST be an outcome of a gate beside passed, failed and unresolved.
- [REQ-2970](state.md#req-2970): Where state exists for several working trees, the harness MUST report the current one by default.
- [REQ-3072](state.md#req-3072): Run state MUST live outside the repository, meaning what a second person on another machine doesn't need to trust the work: the current step, the fact that an approval is pending, the revision counter, and the harness's log of what it did as distinct from the output it found.
- [REQ-3156](state.md#req-3156): A person MUST be able to turn off writing the state directory.
- [REQ-3158](state.md#req-3158): Run state MUST be purgeable on demand.
- [REQ-3224](state.md#req-3224): Where state exists for several working trees, the harness MUST offer to aggregate it across them without assuming that aggregation.

## the-harness-on-itself

- [REQ-1660](the-harness-on-itself.md#req-1660): The harness MUST be developed by its own method in its own repository from the first artifact, its own work kept in the artifact layout it gives its users, produced by the same steps and held to the same obligations.
- [REQ-1662](the-harness-on-itself.md#req-1662): Every requirement MUST declare which of four checks verifies it: a static check, a behavioural fixture, a recorded judgement or a recorded evaluation.
- [REQ-1666](the-harness-on-itself.md#req-1666): The six source harnesses MUST be able to migrate onto the harness without losing behaviour they rely on, demonstrated and not asserted.
- [REQ-1670](the-harness-on-itself.md#req-1670): Where the harness's own development needs a capability not yet built, the shortfall MUST be recorded as an open item, never worked around silently.
- [REQ-1671](the-harness-on-itself.md#req-1671): A determination the harness makes about its own repository MUST move into the harness as a helper once a unit exists to carry it.
- [REQ-1672](the-harness-on-itself.md#req-1672): The harness MUST ship the capability for authoring its own kind of material: skills, commands, agent definitions and the prompts inside them.
- [REQ-1673](the-harness-on-itself.md#req-1673): The harness MUST verify its own repository by running its own steps and its own stages, because a harness checked by a mechanism it doesn't ship hasn't been shown to work.
- [REQ-1674](the-harness-on-itself.md#req-1674): The harness MUST author its own skills, commands, agent definitions and prompts with the authoring capability it ships.
- [REQ-1678](the-harness-on-itself.md#req-1678): A repository MUST be able to author its own material with the harness's authoring capability, held to the same obligations, without that material becoming part of the harness.
- [REQ-3074](the-harness-on-itself.md#req-3074): The trunk's gate MUST pass, so a verification run records its results against the tree it ran on and no stage report stays stale for a finding a record can fix.

## the-method

- [REQ-0192](the-method.md#req-0192): Each step of the method MUST be invocable on its own.
- [REQ-0194](the-method.md#req-0194): Invoking one step MUST NOT perform a later one.
- [REQ-0196](the-method.md#req-0196): Each step MUST state which artifact it produced and where the next step picks up.
- [REQ-0198](the-method.md#req-0198): A step whose input artifact is missing or unapproved MUST refuse to run.
- [REQ-0200](the-method.md#req-0200): A step that refuses MUST say what is missing, without inventing it.
- [REQ-0204](the-method.md#req-0204): The command that drives the chain MUST stop at every approval gate, exactly as the individual step would.
- [REQ-0206](the-method.md#req-0206): The command that drives the chain MUST be resumable: invoked again after an approval, it continues from the step after the one approved, without redoing what is already done.
- [REQ-0208](the-method.md#req-0208): The command that drives the chain MUST report, at every stop, which step it reached, why it stopped and what the next invocation will do.
- [REQ-0209](the-method.md#req-0209): Research MUST challenge the assumptions behind a question before it explores alternatives to it.
- [REQ-0210](the-method.md#req-0210): Invoked again with no approval in between, the command that drives the chain MUST report that it is waiting, without repeating the step.
- [REQ-0211](the-method.md#req-0211): Before research repeats a claim that one tool's published comparison makes about a competing tool, it MUST check the claim against the competing tool itself.
- [REQ-0212](the-method.md#req-0212): The method MUST proceed through six named steps in this order: research, requirements, design, spec, implement, review.
- [REQ-0213](the-method.md#req-0213): A requirement MUST state exactly one obligation.
- [REQ-0214](the-method.md#req-0214): A requirement resting on a claim MUST be traceable to where that claim was recorded.
- [REQ-0215](the-method.md#req-0215): A requirement MUST state what must be true and not how to achieve it.
- [REQ-0216](the-method.md#req-0216): A research artifact MUST list its sources, each identified well enough that a reader can reach it: a link for anything published, and a path with a revision for anything in a repository.
- [REQ-0219](the-method.md#req-0219): A research artifact MUST end in a conclusions section.
- [REQ-0221](the-method.md#req-0221): A conclusion MUST state what must now be true, not what was interesting.
- [REQ-0222](the-method.md#req-0222): Research MUST state the case against the alternative it leads with.
- [REQ-0223](the-method.md#req-0223): A research document MUST NOT cite a requirement.
- [REQ-0225](the-method.md#req-0225): Research MUST support every conclusion with a finding recorded in the same document, and report a conclusion no finding supports as an opinion.
- [REQ-0226](the-method.md#req-0226): A claim recalled and not read MUST be researched or dropped, and is never recorded as a finding.
- [REQ-0227](the-method.md#req-0227): Research MUST read the primary source and not a description of it.
- [REQ-0229](the-method.md#req-0229): Research MUST trace a figure taken from a secondary source to the source it is attributed to, and record the figure as unverified where that source doesn't contain it.
- [REQ-0230](the-method.md#req-0230): A design MUST be expressed as satisfying requirements named by identifier.
- [REQ-0231](the-method.md#req-0231): The notation of a requirement MUST follow the shape of the obligation: plain prose with the modal keywords for a constraint that always holds, and a trigger-and-response form for behaviour that is conditional or unwanted.
- [REQ-0232](the-method.md#req-0232): The design step MUST produce a decision record for each decision it makes.
- [REQ-0233](the-method.md#req-0233): A decision MAY address several requirements.
- [REQ-0234](the-method.md#req-0234): The record check MUST refuse a decision record that names no requirement it addresses.
- [REQ-0235](the-method.md#req-0235): A requirement MAY be addressed by several decisions.
- [REQ-0236](the-method.md#req-0236): The design step MUST state its non-goals.
- [REQ-0242](the-method.md#req-0242): The specification MUST state what the system must do now, derived from the requirements in force and the decisions that shape them.
- [REQ-0243](the-method.md#req-0243): Where two decisions in force address the same requirement and contradict each other, the harness MUST report the contradiction without choosing between them.
- [REQ-0244](the-method.md#req-0244): Every statement in the specification MUST trace to a requirement in force.
- [REQ-0245](the-method.md#req-0245): A user story MUST NOT stand in for a requirement.
- [REQ-0246](the-method.md#req-0246): Checking the record MUST report both directions of the trace between the specification and the requirements in force.
- [REQ-0247](the-method.md#req-0247): A decision record MUST carry its title, its status, the context, the decision and the consequences.
- [REQ-0248](the-method.md#req-0248): The specification MUST be project-level and not owned by the record whose work changed it.
- [REQ-0249](the-method.md#req-0249): The design step MUST close with a premortem: what would have gone wrong, written as though it already had.
- [REQ-0250](the-method.md#req-0250): The specification MUST be divided by the system's own parts and not by how the system is distributed.
- [REQ-0251](the-method.md#req-0251): The harness MUST carry a fixed question set to fall back on when elicitation runs out of ideas.
- [REQ-0253](the-method.md#req-0253): A requirement MUST describe observable behaviour and not a product.
- [REQ-0255](the-method.md#req-0255): Recurring work MUST be authorised once, by the record that establishes it, and needs no new record on each occurrence.
- [REQ-0257](the-method.md#req-0257): Before an amendment blames an artifact, the harness MUST check the check itself.
- [REQ-0259](the-method.md#req-0259): An amendment MUST stop for approval as a change reviewable on its own, apart from the work that revealed the need for it.
- [REQ-0267](the-method.md#req-0267): Implementation MUST read the record it implements and every requirement that record addresses in full, and not a summary of either.
- [REQ-0268](the-method.md#req-0268): An unknown MUST be recorded as an open question classified by what it blocks.
- [REQ-0269](the-method.md#req-0269): Implementation MUST halt when work it depends on has failed.
- [REQ-0270](the-method.md#req-0270): An open question MUST NOT stop a step unless it blocks that step.
- [REQ-0271](the-method.md#req-0271): The requirements step MUST choose a default for every question it didn't ask, so that no obligation is left unstated.
- [REQ-0272](the-method.md#req-0272): Under the full method, the harness MUST NOT implement behaviour that no requirement describes.
- [REQ-0273](the-method.md#req-0273): The requirements step MUST record each default it chose as a choice that was made.
- [REQ-0274](the-method.md#req-0274): When implementation contradicts an approved requirement, the harness MUST stop, and doesn't proceed with code the requirement forbids.
- [REQ-0276](the-method.md#req-0276): A contradiction between the implementation and an approved requirement MUST be routed through an explicit amendment stating the blast radius and the migration.
- [REQ-0277](the-method.md#req-0277): The record MUST be checked by the verification stages on every change.
- [REQ-0285](the-method.md#req-0285): The harness MUST derive the kind of a piece of work from the record that authorised it, and keeps no taxonomy of work types.
- [REQ-0298](the-method.md#req-0298): A record MUST NOT be reported as done while documentation its work invalidated is still published.
- [REQ-0300](the-method.md#req-0300): Where documentation is deliberately not updated, the reason MUST be recorded.
- [REQ-0305](the-method.md#req-0305): A unit of work MUST mark any condition it adds to the repository's definition of done as an addition.
- [REQ-0306](the-method.md#req-0306): Review MUST end in one verdict from a fixed set.
- [REQ-0310](the-method.md#req-0310): Review MUST NOT report what a check already settles, and spends its findings on what only a reader can see.
- [REQ-0311](the-method.md#req-0311): Review MUST read the difference against a recorded base, not against whatever the branch currently sits on.
- [REQ-0312](the-method.md#req-0312): A review finding MUST name the input or condition that makes the code wrong, and anything that can't name one is asked as a question instead.
- [REQ-0313](the-method.md#req-0313): Review MUST assess conformance to the requirements and the quality of the work as two separate judgements.
- [REQ-0314](the-method.md#req-0314): Review MUST attempt to refute each finding before reporting it.
- [REQ-0315](the-method.md#req-0315): Review MUST post its findings to the review system only when asked to, and otherwise reports them in place.
- [REQ-0316](the-method.md#req-0316): Review MUST report a clean result as clean, in one sentence.
- [REQ-0318](the-method.md#req-0318): Review MUST NOT manufacture findings when there are none.
- [REQ-0320](the-method.md#req-0320): Review MUST approve work that improves the state of the codebase, even where the work could be better.
- [REQ-0321](the-method.md#req-0321): A status report MUST lead with the pending approval where there is one.
- [REQ-0322](the-method.md#req-0322): A review MUST order its findings worst first.
- [REQ-0324](the-method.md#req-0324): A review finding that is a preference and not a defect MUST be marked as a preference.
- [REQ-0326](the-method.md#req-0326): A passing set of checks MUST NOT be treated as a substitute for review.
- [REQ-0329](the-method.md#req-0329): The method MUST stop at whether a decision was realised, and doesn't ask whether it was right.
- [REQ-0331](the-method.md#req-0331): A contract spanning several parts MUST have a specification document of its own, not be filed under one of the parts it spans.
- [REQ-0333](the-method.md#req-0333): The specification MUST nest where a part has parts, described at both levels, neither flattened into one document nor scattered across many.
- [REQ-0335](the-method.md#req-0335): A specification document MUST have exactly one subject a reader can name in a phrase.
- [REQ-0337](the-method.md#req-0337): A reader with a question about one subject MUST find the answer in one specification document, not assembled from several.
- [REQ-0339](the-method.md#req-0339): The specification MUST describe how the system is deployed only where deployment is the subject.
- [REQ-0341](the-method.md#req-0341): A specification document's identifier MUST be allocated to its subject and not to a package.
- [REQ-0343](the-method.md#req-0343): The repository MUST declare what its parts are, so that the harness never assumes a part is a unit of installation.
- [REQ-1358](the-method.md#req-1358): A plan MUST mark a step that follows another only for convenience as not blocking.
- [REQ-2130](the-method.md#req-2130): A step of the chain MUST NOT require a practice command, so each practice command stays optional to install.
- [REQ-2131](the-method.md#req-2131): Elicitation MUST read what the repository already contains before it asks a question, and ask only what that reading can't answer.
- [REQ-2132](the-method.md#req-2132): Elicitation MUST present its result in sections and stop after each, because a design presented whole is approved whole.
- [REQ-2133](the-method.md#req-2133): Elicitation MUST refine an idea by asking about it, never by assuming what was meant.
- [REQ-2134](the-method.md#req-2134): Elicitation MUST NOT write an artifact.
- [REQ-2137](the-method.md#req-2137): A survey of options MUST drop an option that is better at nothing, because a survey padded with weak options looks like diligence and manufactures consent.
- [REQ-2138](the-method.md#req-2138): A recommendation MUST carry the condition that would reverse it, or be marked as a preference.
- [REQ-2139](the-method.md#req-2139): The verdicts an assessment may reach MUST include abandoning the idea.
- [REQ-2140](the-method.md#req-2140): The adversarial pass over a draft MUST run before implementation.
- [REQ-2142](the-method.md#req-2142): The model MUST be able to record an insight without a person's prompt, because the party that did the work and holds the numbers is the one that can recognise the insight.
- [REQ-2630](the-method.md#req-2630): A step MUST bound the number of clarifying questions it asks, and declare the bound.
- [REQ-2632](the-method.md#req-2632): A step that validates its own output MUST cap the number of revision rounds, so that the loop ends by design and not by exhaustion.
- [REQ-2638](the-method.md#req-2638): Where the system has an interface, the design MAY produce a contract and a rationale as separate artifacts.
- [REQ-2640](the-method.md#req-2640): Each option in a comparison MUST be stated in the terms its advocate would use.
- [REQ-2642](the-method.md#req-2642): Each option in a comparison MUST name what it is genuinely better at.
- [REQ-2644](the-method.md#req-2644): A comparison of alternatives, in research, in a decision or in a report of options, MUST include doing nothing and evaluate it.
- [REQ-2648](the-method.md#req-2648): A comparison MUST end as decided, deferred or left to discretion, with a deferral naming what it waits on and discretion recorded as a result.
- [REQ-2650](the-method.md#req-2650): A comparison MUST NOT record a decision, and only informs one.
- [REQ-2652](the-method.md#req-2652): A critique of a draft MUST ask what the draft doesn't say, covering repetition, concurrency, a failure after a failure, empty and enormous input, unnamed failure states, assumed ordering, and the assumption the opposite decision would expose.
- [REQ-2694](the-method.md#req-2694): A rule that has to hold every time MUST be enforced by a check or a hook and not by a paragraph.
- [REQ-3100](the-method.md#req-3100): Where work is needed that nothing authorises, its record MUST be written first: a decision for new behaviour, a defect for a departure from what is already required.
- [REQ-3102](the-method.md#req-3102): The record's coverage check MUST be named and run, not implied by a section heading.
- [REQ-3104](the-method.md#req-3104): Work found to be uncovered by a requirement MUST stop and return to the requirements step.
- [REQ-3108](the-method.md#req-3108): A review finding MUST state its kind in its first clause.
- [REQ-3172](the-method.md#req-3172): An acceptance criterion MUST state something the project itself can bring about, so that where realising a decision depends on behaviour a third party controls, the criterion states what the project ships.
- [REQ-3202](the-method.md#req-3202): The harness MUST provide one command that drives the whole chain, so that a record doesn't need one invocation for each of its steps.
- [REQ-3203](the-method.md#req-3203): The instructions for each step of the method except review MUST name where the step's artifact lands, as a location or a path pattern under the record root `.meowpaw/profile.toml` resolves, or under `project/` where the profile declares none.
- [REQ-3216](the-method.md#req-3216): An acceptance criterion no program can check MUST be named in its record as resting on judgement, with the reason, before the implementation starts.
- [REQ-3526](the-method.md#req-3526): The research step MUST dispatch the researcher as a subagent on the cheap model tier, haiku 5.5 on Claude Code and glm 5.3 flash on Pi, with the question and the sources the person named.
- [REQ-3528](the-method.md#req-3528): The requirements built from a research artifact MUST come from its conclusions section and not from its body.
- [REQ-3530](the-method.md#req-3530): Every requirement in force MUST be stated by the specification.
- [REQ-3532](the-method.md#req-3532): Where work running beside it has failed, implementation MUST report the failure and go on without halting.
- [REQ-3534](the-method.md#req-3534): A unit of work MUST NOT remove a condition from the repository's definition of done.
- [REQ-3536](the-method.md#req-3536): The specification MUST NOT use deployment as the key it is organised by.
- [REQ-3538](the-method.md#req-3538): The adversarial pass over a draft MUST produce findings against the draft, never a rewrite of it.
- [REQ-3540](the-method.md#req-3540): The first question asked of any instruction MUST be whether a program could settle it.
- [REQ-3542](the-method.md#req-3542): Where realising a decision depends on behaviour a third party controls, the decision MUST record that dependency as a risk.
- [REQ-3544](the-method.md#req-3544): The research step MUST write the research artifact itself, from `paw template research` and the draft the researcher returns.
- [REQ-3546](the-method.md#req-3546): Once it has written the research artifact, the research step MUST run `paw check`.
- [REQ-3548](the-method.md#req-3548): Once it has run `paw check` on the research artifact, the research step MUST stop at the gate.

## the-reset

- [REQ-5500](the-reset.md#req-5500): After a reset, the record MUST hold only the vision, the specifications, the requirements, the defects not done, the decisions still in work, the reset's mapping and their indexes.
- [REQ-5502](the-reset.md#req-5502): An agent MUST write the reset's rebuilt specifications, consolidated requirements and mapping.
- [REQ-5504](the-reset.md#req-5504): The reset's mapping MUST give every artifact the record held before the reset exactly one outcome: kept, merged into a named requirement, moved into a named specification, or dropped with its reason.
- [REQ-5506](the-reset.md#req-5506): A program MUST report each artifact the record held before the reset that the mapping gives no outcome.
- [REQ-5508](the-reset.md#req-5508): Before a record is deleted, every reason and every reversal condition in it that still constrains the system MUST be stated in the specification it constrains.
- [REQ-5510](the-reset.md#req-5510): The frozen check MUST pass the deletion or the amendment of an approved record only where a decision, or the reset's mapping, in the same change authorises it.
- [REQ-5512](the-reset.md#req-5512): A requirement in force MUST pass the record's checks with no decision addressing it.
- [REQ-5514](the-reset.md#req-5514): Where no decision addresses a requirement, the record MUST report it built when a specification states its behaviour as built, and open otherwise.
- [REQ-5516](the-reset.md#req-5516): A specification MUST mark each behaviour it states that isn't built yet, so a reader can tell it from built behaviour.
- [REQ-5518](the-reset.md#req-5518): The record's checks MUST report a citation of an identifier of any kind that resolves to no artifact, in a living document and in the repository's other Markdown.
- [REQ-5522](the-reset.md#req-5522): Every defect not done MUST keep its identifier and its file through the reset.
- [REQ-5524](the-reset.md#req-5524): The constitution MUST state when an approved record may be deleted, and what records the deletion.
- [REQ-5530](the-reset.md#req-5530): The record MUST resolve a deleted artifact's identifier to a statement saying it was deleted, and where git history holds it.
- [REQ-5532](the-reset.md#req-5532): When a deleted decision or defect has an open issue, the issue MUST be closed as not planned.
- [REQ-5534](the-reset.md#req-5534): `paw reset` MUST print, writing nothing, the mapping it would write, with one outcome for every artifact the record holds.
- [REQ-5536](the-reset.md#req-5536): Where no mapping exists, `paw reset --write` MUST write one, naming the commit it read as its base.
- [REQ-5538](the-reset.md#req-5538): Where the mapping exists, `paw reset --write` MUST delete each artifact the mapping doesn't keep, and nothing else.
- [REQ-5540](the-reset.md#req-5540): `paw reset --write` with nothing left to delete MUST change nothing.
- [REQ-5542](the-reset.md#req-5542): The harness MUST ship a skill a person invokes that runs a reset, from writing the mapping through an agent's consolidation to the deletion.

## the-short-chain

- [REQ-3602](the-short-chain.md#req-3602): The record MUST NOT store or derive any state of a requirement after closed.
- [REQ-3610](the-short-chain.md#req-3610): A requirement that an open defect names in `violates` MUST be reported open until the defect is closed.
- [REQ-3614](the-short-chain.md#req-3614): The repository MUST NOT hold the kept output of a run of its checks.
- [REQ-3620](the-short-chain.md#req-3620): The chain's status MUST NOT name as next a step whose work has already landed.
- [REQ-3624](the-short-chain.md#req-3624): The method MUST NOT dispatch an agent to review a record.
- [REQ-3632](the-short-chain.md#req-3632): Checking the documentation MUST report a living page that states a number of the method's steps other than the number the method names.
- [REQ-3634](the-short-chain.md#req-3634): The unit that runs a repository's declared checks MUST be named for what it does for the reader.
- [REQ-3636](the-short-chain.md#req-3636): When a unit is renamed, installing or running it under its old name MUST keep working for one release and say it is deprecated.
- [REQ-3644](the-short-chain.md#req-3644): The implementation MUST NOT modify, delete, skip or weaken a test written ahead of it, except in a commit of its own whose message says why the test was wrong.
- [REQ-3654](the-short-chain.md#req-3654): The marketplace MUST NOT ship a unit whose only purpose the chain no longer has, beyond the one release a rename keeps a stub.
- [REQ-3658](the-short-chain.md#req-3658): A record written on the one-pull-request path MUST meet every rule a draft of its kind meets before its status is set to approved.
- [REQ-3668](the-short-chain.md#req-3668): The work of one decision or one defect MUST map to one tracker issue, one branch and one pull request, from its research or its record to the merge of its completed work.
- [REQ-3670](the-short-chain.md#req-3670): A decision or defect that would not be one reviewable pull request MUST be split into smaller records before its work starts.
- [REQ-3672](the-short-chain.md#req-3672): A decision MUST carry a `## Plan` of ordered steps that an implementer can follow with no access to the conversation that produced it.
- [REQ-3674](the-short-chain.md#req-3674): A defect whose triage enters at implement MUST carry a `## Plan` of ordered steps.
- [REQ-3676](the-short-chain.md#req-3676): The `## Plan` of an approved decision or defect MUST stay editable until the record is done, and freeze with the rest of the record once it is.
- [REQ-3678](the-short-chain.md#req-3678): A decision or defect whose work is complete MUST store `status: done`, set by one command in the pull request that completes it.

## tracker

- [REQ-1351](tracker.md#req-1351): Which tracker a repository uses, if any, MUST be declared in its profile.
- [REQ-1354](tracker.md#req-1354): An issue the harness projects MUST cite the requirement identifiers it closes and not paraphrase them.
- [REQ-1355](tracker.md#req-1355): Synchronisation MUST be deterministic.
- [REQ-1356](tracker.md#req-1356): An issue the harness projects MUST state its dependencies and the reason for each.
- [REQ-1366](tracker.md#req-1366): Where the grouping mechanism does not support the tracker's own automatic closing, the harness MUST say so rather than rely on it.
- [REQ-1368](tracker.md#req-1368): The harness MUST verify that a link it created exists by reading it back from the tracker.
- [REQ-1370](tracker.md#req-1370): Where a link cannot be made by the mechanism the harness used, the harness MUST report it rather than leave text that silently does nothing.
- [REQ-1372](tracker.md#req-1372): The artifacts in the repository MUST be the system of record for what is being built and what was decided, with a tracker only a projection of them.
- [REQ-1380](tracker.md#req-1380): The method MUST complete with no tracker at all, with no step, gate or obligation written to depend on one.
- [REQ-1384](tracker.md#req-1384): The tracker mapping MUST be recoverable from the repository alone.
- [REQ-1390](tracker.md#req-1390): The harness MUST project the record onto whichever tracker the repository declares as a mapping, never as an integration, so that no one tracker is privileged by the design.
- [REQ-1392](tracker.md#req-1392): Synchronisation MUST state conflict authority for each field and not once for all fields.
- [REQ-1396](tracker.md#req-1396): A write that a synchronisation makes MUST be marked as coming from a synchronisation.
- [REQ-1398](tracker.md#req-1398): A marked write MUST NOT enqueue another synchronisation, or the synchronisation loops.
- [REQ-1400](tracker.md#req-1400): Synchronisation MUST poll on demand and not wait to be notified.
- [REQ-1402](tracker.md#req-1402): The harness MUST be able to project the record onto a tracker by ordinary commands with no tool installed, producing the same mapping and the same links the tool would.
- [REQ-2584](tracker.md#req-2584): The harness MUST use a keyword that closes a tracked item only where merging the change finishes the work.
- [REQ-2586](tracker.md#req-2586): The harness MUST report which link it made.
- [REQ-2588](tracker.md#req-2588): Where a tracker derives its link from a branch name, the harness MUST cite the tracker's own identifier.
- [REQ-3322](tracker.md#req-3322): The read-back of the issues a projection run created MUST include every such issue the tracker still holds, whichever request was the run's first.
- [REQ-3326](tracker.md#req-3326): When the tracker rejects the run's credential, the run MUST NOT send another request with it.
- [REQ-4002](tracker.md#req-4002): Where a repository declares a tracker, the harness MUST be able to project each approved decision or defect onto one issue, recording the issue and a fingerprint of what it wrote on the decision or defect.
- [REQ-4700](tracker.md#req-4700): A synchronisation MUST apply the change of the one side that changed since the last synchronisation, and the record's change where both sides changed.
- [REQ-4702](tracker.md#req-4702): A synchronisation MUST NOT write a title or a body from the tracker into an approved record, and reports the difference instead.
- [REQ-4704](tracker.md#req-4704): The tracker mapping MUST carry a fingerprint of the tracker side at the last synchronisation, beside the fingerprint of the record side.
- [REQ-4708](tracker.md#req-4708): Synchronisation MUST be idempotent.
- [REQ-4710](tracker.md#req-4710): The harness MUST reference a tracked item, and never close it, from one part of a series.
- [REQ-4712](tracker.md#req-4712): The harness MUST NOT report the status a link will result in, because the mapping from an event to a status is team configuration the harness cannot see.
- [REQ-4714](tracker.md#req-4714): Where a tracker derives its link from a branch name, the harness MUST put the tracker's own identifier in the branch name.

## unattended-runs

- [REQ-2370](unattended-runs.md#req-2370): Unattended approval MUST be a route the harness declares and records in the run's own report like any other classification, and never a mode it enters.
- [REQ-2372](unattended-runs.md#req-2372): An unattended run MUST NOT cross a gate beyond those fixed before it starts.
- [REQ-2376](unattended-runs.md#req-2376): An unattended run MUST NOT merge to a protected branch unless the repository has explicitly opted in to that.
- [REQ-2380](unattended-runs.md#req-2380): An approval the harness makes on its own behalf MUST be made against written principles, which are the constitution, the requirements in force and the record that authorised the work, and never on preference.
- [REQ-2382](unattended-runs.md#req-2382): An unattended run MUST find and fix its own faults in a pass separate from accepting the result.
- [REQ-2384](unattended-runs.md#req-2384): Every artifact an unattended run approves MUST carry, in its pull request, an approval naming the harness and the run's id.
- [REQ-2386](unattended-runs.md#req-2386): An unattended run MUST produce a list of what it couldn't do, built mechanically from the denials its own guards made and the gates it declined to cross.
- [REQ-2388](unattended-runs.md#req-2388): An unattended run MUST declare the permission posture it runs under, and never inherit whatever the session would default to.
- [REQ-2390](unattended-runs.md#req-2390): Where no person is available, an unattended run MUST deny each call to a tool that requires a person, so the run decides the question itself.
- [REQ-2396](unattended-runs.md#req-2396): An unattended run MUST have both filesystem and network isolation in force.
- [REQ-2398](unattended-runs.md#req-2398): The hosts an unattended run can reach MUST be listed one by one, and never allowed by a broad pattern.
- [REQ-2400](unattended-runs.md#req-2400): Credentials MUST be removed from the environment of everything an unattended run executes.
- [REQ-2402](unattended-runs.md#req-2402): An unattended run MUST NOT take instructions from external material it didn't fetch as a declared source.
- [REQ-2404](unattended-runs.md#req-2404): The design of an unattended run MUST NOT treat sandboxing as a complete isolation boundary.
- [REQ-2406](unattended-runs.md#req-2406): An unattended run MUST NOT amend an approved requirement or withdraw an approved decision unless the repository has declared that its unattended runs may.
- [REQ-3714](unattended-runs.md#req-3714): An unattended run MUST decide each approval gate and each clarifying question itself, against the written principles, without asking the person anything.
- [REQ-3716](unattended-runs.md#req-3716): An unattended run MUST push its branch, open its pull request, merge it once its checks pass and run the declared release command, each on its own decision.
- [REQ-3718](unattended-runs.md#req-3718): An unattended run MUST keep every prohibition the constitution states, including that it merges only after the gate has passed.
- [REQ-3720](unattended-runs.md#req-3720): Where `paw status` has no line beginning `next:` and no decision names the open requirements, an unattended run MUST choose the next block of them itself, one topic with neighbouring identifiers that skips postponed requirements and those an approved decision addresses.
- [REQ-3722](unattended-runs.md#req-3722): An unattended run MUST release only with the release command the profile declares, and report the release as unresolved where the profile declares none.
- [REQ-3734](unattended-runs.md#req-3734): An unattended run MUST NOT take the absence of findings as acceptance of its result.
- [REQ-3736](unattended-runs.md#req-3736): An unattended run MUST list in its report, as a harness decision, each push, pull request, merge and release command it ran on its own decision.
- [REQ-3738](unattended-runs.md#req-3738): Where an unattended run chooses the next block of open requirements itself, it MUST mark the choice in its report as a harness decision.

## universality

- [REQ-0070](universality.md#req-0070): A file in the harness that carries the method MUST NOT name a programming language, a framework, a build tool, a file extension or a problem domain.
- [REQ-0072](universality.md#req-0072): Knowledge of a specific language, platform, tool or domain, including an external tool the harness itself uses, MUST be confined to separately installable units that a repository can omit.
- [REQ-0077](universality.md#req-0077): A kernel unit MUST NOT name, point to or load a unit outside the kernel.
- [REQ-0078](universality.md#req-0078): The harness MUST resolve language-specific behaviour per location in a repository, activating each pack where its marker is found, never once for the whole repository.
- [REQ-0079](universality.md#req-0079): Where a unit outside the kernel uses another unit's program and that unit isn't installed, it MUST report the check that program would have made as unrun, never as passed.
- [REQ-0080](universality.md#req-0080): The harness MUST support work that isn't code, including specifications, documentation, decision records and configuration, through the same method and the same gates.
- [REQ-0082](universality.md#req-0082): A unit that knows a tool MUST NOT write or amend that tool's configuration in the repository it works in.
- [REQ-0083](universality.md#req-0083): A pack MUST carry the knowledge a reviewer needs for its language beyond the commands, because what makes code wrong in one language can't be derived from the stages.
- [REQ-0085](universality.md#req-0085): A pack MUST state the versions of its toolchain it is current as of, because a toolchain's defaults change under the same command name.
- [REQ-0086](universality.md#req-0086): The method MUST complete with no external tool and no unit for one installed, so no step, gate or obligation of the method depends on one.
- [REQ-0090](universality.md#req-0090): The harness MUST make the smallest change that is correct.
- [REQ-0092](universality.md#req-0092): The harness MUST read a file before writing to it.
- [REQ-0094](universality.md#req-0094): Where a language server is available, the harness MUST use it for any question about a symbol, never a text search.
- [REQ-0096](universality.md#req-0096): An answer derived from a text search MUST state what the search can't cover.
- [REQ-0098](universality.md#req-0098): The harness MUST NOT reformat while it changes behaviour, because the two can't be told apart in the diff.
- [REQ-3040](universality.md#req-3040): The harness MUST layer the profile itself, with each per-part profile declaring what it needs, and never rely on the platform inheriting settings from a parent directory.
- [REQ-3042](universality.md#req-3042): A gate MUST resolve its stages for the part it was invoked for and cover that part alone.
- [REQ-3043](universality.md#req-3043): Every report MUST name the scope it ran in.
- [REQ-3044](universality.md#req-3044): The harness MUST record the directory a run started in as part of the run's state, because that directory decides file access, which instructions load and which settings apply.
- [REQ-3046](universality.md#req-3046): The record MUST stay at the repository root, with the specification the only artifact divided by part.
- [REQ-3050](universality.md#req-3050): A unit's description MUST lead with the words a request would contain, which is the documented mitigation for a crowded list.
- [REQ-3052](universality.md#req-3052): Where parallel agents work in sparse working trees, the sparse paths MUST list every directory any of them needs, including the repository's configuration directory.
- [REQ-3054](universality.md#req-3054): Settings that must apply inside a working tree MUST live in the repository root's settings file, because a session in a working tree loads from that tree's root.
- [REQ-3056](universality.md#req-3056): The harness MUST treat a read denial as a strong default and never as a boundary, because a shell search over a directory holding denied files still returns them.

## upgrade

- [REQ-5300](upgrade.md#req-5300): The harness MUST offer an upgrade command beside init and onboard that moves a repository's record to the form the harness requires.
- [REQ-5302](upgrade.md#req-5302): The upgrade MUST report what it would change and write nothing unless asked to write.
- [REQ-5304](upgrade.md#req-5304): The upgrade MUST move every epic and task, unchanged, to an archive under the record's root that `paw` reads and resolves by identifier.
- [REQ-5306](upgrade.md#req-5306): The upgrade MUST add each open task to the `## Plan` of the live decision or defect that authorises it, directly or through its epic.
- [REQ-5308](upgrade.md#req-5308): The upgrade MUST archive an open task with no live authority and report it by identifier as needing a decision.
- [REQ-5310](upgrade.md#req-5310): The upgrade MUST store `done` on each decision and defect that the old marks derive as complete.
- [REQ-5312](upgrade.md#req-5312): The upgrade MUST remove the retired step from the gates a profile declares.
- [REQ-5314](upgrade.md#req-5314): An upgrade run on a record already in the required form MUST change nothing and say so.

## verification

- [REQ-0130](verification.md#req-0130): The harness MUST expose exactly five verification stages, named `format`, `lint`, `check`, `test` and `build`, for formatting, static analysis, type checking, tests and build, with no unit adding a sixth.
- [REQ-0132](verification.md#req-0132): Everything the harness settles mechanically MUST go through the five verification stages.
- [REQ-0133](verification.md#req-0133): A pack MUST identify the toolchain it serves by a marker file in the repository.
- [REQ-0134](verification.md#req-0134): A stage MUST resolve to a concrete command from the repository's own declaration first and an installed unit's detection second, and from nothing else.
- [REQ-0135](verification.md#req-0135): A failing stage MUST be reported with the failing portion of its output in context.
- [REQ-0136](verification.md#req-0136): When a stage resolves to no command, the harness MUST report it as unresolved, never as passed.
- [REQ-0137](verification.md#req-0137): Checking the record MUST change nothing in it.
- [REQ-0139](verification.md#req-0139): Checking coverage MUST report an item whose own links resolve where a provider further up its chain is uncovered.
- [REQ-0140](verification.md#req-0140): The harness MUST be able to run a stage over a subset of the work, such as one test, one file or one directory, where the underlying tool supports it.
- [REQ-0141](verification.md#req-0141): A citation MUST be reported as suspect where the artifact it names was revised after the citation was written.
- [REQ-0142](verification.md#req-0142): Where the underlying tool can't run over a subset, the harness MUST say so in place of running the whole and reporting it as the subset.
- [REQ-0143](verification.md#req-0143): An artifact that nothing cites and that cites nothing MUST be reported.
- [REQ-0144](verification.md#req-0144): A stage's result MUST record the exact command executed, its exit status and its output.
- [REQ-0145](verification.md#req-0145): Checking the record MUST check the shape of each artifact.
- [REQ-0146](verification.md#req-0146): Evidence MUST cite a recorded stage result in place of restating it.
- [REQ-0147](verification.md#req-0147): A judgement MUST be declared as a judgement and never encoded as a check.
- [REQ-0148](verification.md#req-0148): The harness MUST NOT report work as complete while a stage relevant to the change is failing or unresolved, unless a person has explicitly accepted that state.
- [REQ-0149](verification.md#req-0149): An agent MUST NOT judge work it produced.
- [REQ-0150](verification.md#req-0150): The harness MUST be able to report, for every stage, whether it resolves, to what and from where, without running any of them.
- [REQ-0151](verification.md#req-0151): A judge MUST NOT be told which candidate it produced.
- [REQ-0154](verification.md#req-0154): When a stage is unresolved, the harness MUST state whether nothing can resolve it for this language or nothing in this repository has.
- [REQ-0157](verification.md#req-0157): An agent's judgement MUST NOT be reported as a person's.
- [REQ-0158](verification.md#req-0158): The harness MUST NOT substitute a command it guessed for a stage that doesn't resolve.
- [REQ-0161](verification.md#req-0161): The harness MUST be able to report how much of its requirement set rests on judgement and how much on a mechanical check.
- [REQ-2830](verification.md#req-2830): A rule that doesn't state its reason MUST be reported as a finding.
- [REQ-2928](verification.md#req-2928): A check this repository runs against its own tree MUST run the binary that tree builds, never an installed release of the harness.
- [REQ-4200](verification.md#req-4200): Living and shipped text MUST call `format`, `lint`, `check`, `test` and `build` stages, with each page that introduces the word defining them as independent.
- [REQ-4202](verification.md#req-4202): A repository's profile MUST declare the five stages under a `[stages]` table.
- [REQ-4204](verification.md#req-4204): A profile that declares the five stages under a `[verbs]` table MUST still resolve them, with a report naming `[stages]` as the table to use.
- [REQ-4300](verification.md#req-4300): The `test` stage MUST finish within 300 seconds on the owner's machine, with the units' binaries already built.
- [REQ-4302](verification.md#req-4302): Where a judge can't be kept from knowing which candidate it produced, the result MUST be reported as self-assessed and not as a judgement.

<!-- /meow-flow index -->
