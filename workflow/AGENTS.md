<!-- Managed by sally_workflow (https://github.com/SallySoul/sally_workflow): do not edit it here; change it there and run tools/workflow/sync.py. -->
# Workflow rules

The workflow rules dreamfly shares with other projects. The root
`AGENTS.md` holds what is dreamfly's own (the project, its layout,
conventions and build); read both. Where they disagree, stop and ask.

## How to work here

1. **Read before designing.** Before a non-trivial change, read
   `design_docs/README.md`, then the relevant ADRs and the component's
   `AGENTS.md` and `DESIGN.md`.
2. **Design before code for anything architectural.**
   Crates, the render pipeline and its passes, how a scene is described to the shaders, the boundary between Rust and WGSL, public APIs:
   write or update a proposal from `design_docs/_template.md` (other
   kinds of proposal have their own templates; `workflow/design_docs.md`)
   and get agreement before implementing. Once accepted, `/implement-proposal
   <path>` (Claude Code) runs its steps one session and PR at a time.
3. **Never edit an accepted ADR's decision.** Write a new numbered ADR that
   supersedes it, and update both files' `Superseded by` / `Supersedes` lines.
4. **Keep docs in sync in the same change.** If code changes how the system
   works, update `architecture.md`. If you add, rename or change the lifecycle
   status of a doc (Draft, Proposed, Accepted, On Hold, Implemented,
   Superseded), update `design_docs/README.md`; a report gets its row in
   `design_docs/reports/README.md`. Step-by-step progress goes in the doc's
   own Implementation steps (ticked, with PR numbers), not its Status line
   or the index; what the owner decided goes in its Decisions table.
5. **Respect invariants** listed in component `AGENTS.md` files. If a change
   needs to break one, stop and ask.
6. **Do not mark open questions as decided** unless the owner has decided them.
7. **Managed files are not edited here.** The files listed in
   `workflow.lock` are written by `tools/workflow/sync.py` from
   sally_workflow, and `tools/workflow/sync.py --check` fails once one is
   edited. A change to one is made in sally_workflow and reaches this
   project by a sync.

## Pull requests

- Commit or push only when asked.
- **PR descriptions are short**, two or three lines: one or two sentences
  on what the PR is (naming the proposal and step, if any), then the
  checks that ran, ending with the summary line of `python3 tools/workflow/ci.py`. No
  tables, ledgers, hand-over lists or notes for the owner, and no PR
  comments. Everything the owner must read or decide goes in the
  session's final message (the **hand-over**), in full. Anything a later
  reader needs that the diff does not show goes in the source: the
  proposal's **Step notes**, a comment beside the text or code it
  concerns, or a report.

## Where the rest is

- `workflow/README.md`: the owner's cheat sheet for this workflow. It
  summarizes these rules, `tex/WORKFLOW.md` and the skills.
- `workflow/design_docs.md`: the statuses, the choice of template and how
  the indexes are kept.
- `.claude/skills/`: `/implement-proposal` and `/tex-topic`.
