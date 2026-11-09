# Workflow

How work goes from an idea to a release. Agents follow it; so do people.

```
plan (conversation) ──/to-spec──► spec issue on GitHub
                    ──/to-tickets─► ticket issues (#n), "Blocked by" links
pick an issue ──/implement──► branch <n>-slug → commits → PR "feat: …" (Fixes #n)
review + CI green ──squash-merge──► main ──► release PR ──merge──► signed release
```

## Tracker: GitHub Issues

- A spec is one issue labelled `spec`; its tickets are sub-issues, or list
  their blockers as "Blocked by #n".
- Triage labels: `needs-triage` (not yet understood), `ready-for-agent`
  (fully specified, an agent can take it), `ready-for-human` (needs
  judgement or credentials). `to-spec` and `to-tickets` apply
  `ready-for-agent`.
- A PR whose body says `Fixes #n` closes the issue when it merges.

## Branches, commits and PRs

- Never commit to `main` directly. Branch from `main` as `<n>-<slug>`;
  without an issue, `<type>/<slug>`.
- Commits on the branch are free-form; the **PR title** becomes the squash
  commit and must be a Conventional Commit: `feat:`, `fix:`, `perf:`,
  `refactor:`, `docs:`, `test:`, `ci:`, `chore:`, optional scope
  (`fix(browser): …`), `!` for breaking. CI checks it.
- PR body: the `pr` skill's template, ending with `Fixes #n` (one line per
  issue).
- Merge with squash only, after CI is green and `/verify` passed. The branch
  is deleted on merge.

## Releases

Merged `feat:`/`fix:` titles accumulate in the release PR; merging it
publishes. See the `release` skill.
