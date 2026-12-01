Title: Sync upstream master (post-0.9.5) into the fork (QL-850)

Merges upstream `herdrdev/herdr` master `e8d7d970` (#6107, 2026-11-20, after v0.9.5) into fork `master` `72ec581c`. Upstream had 168 commits since the shared base `5a649142` (0.9.1). The fork carried 97, of which 64 were process bookkeeping.

## Workflow files

At Kyle's request, this sync changes code only. The fork doesn't use upstream's GitHub workflows, so the six `.github/workflows` files that upstream changed (`ci.yml`, `build-artifacts-manual.yml`, `nix.yml`, `preview.yml`, `release.yml`, and the new `stale-close.yml`) stay as they are on fork master. That's commit `90e97a26`. Future syncs should do the same.

## Runtime decisions

- **Handoff redraw nudge:** keeps the fork's nudge, which fires as soon as ownership commits. Upstream now waits for the first client to attach, and Earshot is API-only, so that might never happen.
- **Live handoff:** takes upstream's handoff `agent_state` and keeps the fork's unconditional primary-screen replay.
- **Completion latching:** keeps the QL-55 fix, so a focused client no longer acknowledges completions.
- **Detached split sizing:** adopts upstream #4873. A pane split off while no client is attached starts at its layout share. The source pane keeps its grown size, and new tabs (`agent.start`) still get the full headless size.
- **Earshot's JSON API:** protocol 22 is unchanged. Upstream's changes are additive (for example the optional `AgentInfo.completion_seq`). The fork changes nothing in `src/api`.

## Manifests

- **Codex:** upstream's manifest replaces the fork's (patches 9, 10 and 15 dropped; Codex isn't in active use). The two fork tests and the fixture that pinned those rules are removed. The guest's local `codex.toml` override still shadows the bundled manifest.
- **Claude:** three-way merge. Keeps the fork's rules and adds upstream's `live_blocked_form_named_session` (#5192).
- **agy:** the fork's rules beat upstream's `2026.10.05.1` on every compared state, with one exception. Evidence: live agy 1.5.21 on the guest plus every checked-in agy fixture, each classified offline with one debug build per manifest. The full per-rule table is in FORK.md, section 16.
  - Upstream has no positive idle rule. It reaches idle only through `default_known_agent_idle_fallback`, which Earshot never treats as answerable. The two sides have different goals here.
  - Upstream reads the real 1.3.5 file-access dialog as idle. Ours is better here.
  - Trust, permission, question, cancel-footer and spinner rules have the same goal on both sides and produce the same results.
  - **Fixed:** agy 1.5.21 adds `· N task(s) · /tasks` to the input-ready footer, so the fork's `background_tasks_working` reported a finished turn as working. That contradicts the fork's own patch 13, and it's upstream's goal too. The rule and its veto are removed. The idle screen with a background task is now positive idle, and an active turn with a background task still reads working.

## Validation

- `cargo nextest run`: 3987 passed, 16 skipped.
- `cargo fmt --check` and `cargo clippy --all-targets --locked -D warnings` are clean.
- `scripts/agent_detection_manifest_check.py` passes, as do the 150 maintenance unittests and the UI hot-path architecture test (all run with Python 3.13).
- **Not run:** the bun suites (integration assets, docs contract, release workflows) because bun isn't installed here, and Windows cross-lint (SDK configuration absent).
- `just` isn't installed, so each recipe was run by hand.
- agy live smoke in a disposable named session covered trust, fresh idle, idle in all four modes, working, command approval, background-task idle, and an active turn with a background task. The session and its outer pane were removed afterwards, and no probe artifacts remain.

## Not done

- Not built for install, installed, or handed off.
- The `+fork.N` label stays at 9, so a build reports `0.9.5+fork.9`. Bump it when cutting an install.

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_014iKvMC5WKN7xifkwwf8Fqe
