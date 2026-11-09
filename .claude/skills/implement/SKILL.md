---
name: implement
description: "Implement a piece of work based on a spec or set of tickets."
disable-model-invocation: true
---

Implement the work described by the user in the spec or tickets, following `docs/workflow.md`.

If the user passes an issue reference (`#n`), fetch it with `gh issue view <n>` and state its title before starting. If the reference is ambiguous, ask. Check its blockers are closed; if not, say so and stop.

Start from an up-to-date `main` on a new branch named after the issue (`<n>-<slug>`). Never commit to `main`.

Call the Skill tool with "tdd" where possible, at pre-agreed seams.

Run typechecking regularly, single test files regularly, and the full test suite once at the end.

Once done, call the Skill tool with "verify", then with "code-review" to review the work.

Commit your work to the branch, push it and open a PR (`gh pr create`): the title is a Conventional Commit (`feat: …`, `fix(scope): …`) describing the change for the changelog, the body follows the "pr" skill and ends with `Fixes #n`. Don't merge it; report the PR link.
