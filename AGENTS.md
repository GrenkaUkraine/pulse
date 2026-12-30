# Working on Pulse IDE

## Communication and approval

- Keep explanations direct, practical and reasonably short.
- Explain what a change achieves and what remains unfinished. Avoid long reports
  about routine tool calls or unnecessary theory.
- Distinguish discussion from implementation. Requests such as "explain", "show an
  example", "what next" and "review" do not authorize source changes.
- Keep changes focused on the requested task and respect any requested approval
  checkpoints. A proposed backlog does not authorize unrelated implementation.
- Complete authorized work and its relevant checks without repeatedly asking for
  confirmation. Clarify material ambiguities before making dependent changes.
- For guidance-only requests, provide explanations, file locations and useful
  commands without modifying source.
- Before implementing, inspect the current code and Git status. Preserve existing
  user changes, including staged changes. Report unrelated findings separately.

## Code and structure

- Follow existing repository conventions for identifiers, UI text and documentation.
- Follow the surrounding code and existing formatter configuration: Rustfmt for
  Rust and Biome for TypeScript/TSX. Do not reformat unrelated files.
- Keep code readable and structured by responsibility. Split a module when it
  mixes concerns or hides reusable logic, rather than to meet a line-count limit.
- Keep related logic together. Avoid many tiny forwarding files, generic service
  layers, factories or abstractions that have no concrete use.
- Extract repeated behavior when its rules should remain identical. Do not merge
  superficially similar code with different semantics into a configurable monster.
- Reuse existing domain types and helpers. Keep necessary boundary DTOs and
  conversions explicit; avoid parallel models for the same concept without a reason.
- Core should enforce its own model invariants. IPC validation and frontend
  previews supplement those invariants.
- Preserve dependency direction. Pass required data or dependencies explicitly
  instead of importing a store back into the modules that construct it.
- During refactoring, preserve observable behavior, persisted formats and generated
  C++ semantics. Propose intentional behavior changes separately.
- Do not add legacy paths, compatibility layers or migrations without an actual
  compatibility requirement. This project is still under active development.
- Add comments only when they explain a non-obvious constraint or decision.
  Avoid narrating straightforward code.

## Frontend and visible UI

- Use the existing React, TypeScript, Zustand, Tailwind and Radix UI patterns.
- Use existing Radix/Tailwind tokens, shared controls and the `cn` helper. Do not
  introduce separate CSS files for styling that existing utilities already express.
- Do not change visible UI, styling, spacing or layout unless that step explicitly
  authorizes it. An internal refactor should preserve the current appearance.
- If an internal change needs a UI adjustment outside the requested scope,
  describe it separately and leave a targeted TODO where useful.
- Simple arithmetic/value nodes should omit redundant input titles when the
  meaning is already clear. Preserve titles where they communicate distinct roles.

## Scope, verification and Git

- Keep features, dependencies, documentation and configuration changes relevant
  to the task. Add focused tests when needed to verify meaningful behavior; avoid
  redundant tests or new testing infrastructure for routine changes.
- Run existing checks appropriate to the changed area. Prefer targeted checks;
  broaden them when a shared contract or dependency changes.
- For compiler refactors, compare generated source, module files, libraries and
  relevant diagnostics before and after. Compilation alone does not establish
  equivalent generated behavior.
- Temporary verification scripts may live in ignored `target/`; do not commit them
  or turn a focused refactor into a new testing framework.
- Clearly distinguish checks actually run from manual checks still needed.
  Provide concrete short steps for desktop behavior that could not be verified.
- Do not stage, commit, amend, rebase, reset or push unless explicitly asked.
  Never discard unrelated work.
- When useful, suggest one concise commit subject matching the repository:
  `refactor: ...`, `feat: ...`, `fix: ...`, `perf: ...`, `chore: ...`, `style: ...`.
- Finish with the result, important limitations and relevant verification. Keep
  commit suggestions and proposed next steps brief.

## Repository map

- `crates/pulse-core`: graph, nodes, ports, values, variables and board/project models.
- `crates/pulse-nodes`: built-in JSON definitions, catalog and node validation.
- `crates/pulse-codegen`: lowering providers, expressions and C++ module descriptions.
- `crates/pulse-compiler`: graph analysis, diagnostics and C++ generation.
- `crates/pulse-platformio`: toolchain setup, workspaces, builds, uploads and serial I/O.
- `apps/pulse-ide/src-tauri`: desktop commands, editor state and application services.
- `apps/pulse-ide/src`: frontend features, layouts and shared UI.
