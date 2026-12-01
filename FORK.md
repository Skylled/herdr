# Fork patches

This is a fork of [herdrdev/herdr](https://github.com/herdrdev/herdr), maintained
for Earshot's needs. Upstream is a human-facing terminal multiplexer; we drive it
programmatically, and some of its defaults are wrong for that. We carry our own
patches rather than trying to land them upstream.

Upstream does not accept unsolicited pull requests (`CONTRIBUTING.md`); our GitHub
account is not in `.github/APPROVED_CONTRIBUTORS`. That is settled and is not a
thing to retry per patch. "Should go upstream" below means *file a bug report*,
never *open a PR*.

**Closes Quest Log #86.** Keep this file current in the same commit as any patch
change — that is the whole point of it.

Last audited **2026-09-26**, against `codex/rebase-upstream-2026-09-21` at
`9136cc19`, on the VM (`Kyles-Virtual-Machine`). Install and supervision
sections revised **2026-10-02** for the guest-era setup and the `fork.5`
install (QL-283). `fork.5` was installed on the guest the same day and verified
live; QL-283 is closed.

## At a glance

| # | Patch | Quest Log | On build branch | Installed on VM | Should go upstream |
|---|---|---|---|---|---|
| 1 | Alt-screen read truncation | #14 | yes, `618ef5c3` | yes | bug report, maybe |
| 2 | Completion latched regardless of focus | #55 | yes, `489e17b2` | yes | no |
| 3 | Focused client no longer erases a completion | #55 | yes, `1673030a` | yes | no |
| 4 | Completion when no client attached | #55 | **no** (superseded) | no | no |
| 5 | agy permission prompt + trust dialog | #104 | yes, `bbee2342`, `a84932a7` | yes, live | bug report |
| 6 | agy prompt box idle rule | #104 | yes, `90095251` | yes, live | bug report |
| 7 | `+fork.N` version label | #86 | yes, `c345b7c0` + bumps | yes | no |
| 8 | Synthetic blocker-gate engine tests | #104 | yes, `9136cc19` | yes (tests only) | no |
| 9 | Codex 0.158 startup update chooser | #201 | `origin/master` (fork PR 3) | in `fork.5`, installed; shadowed by the VM codex override | bug report |
| 10 | Codex queued questions during Working | #239 | `origin/master` (fork PR 4) | in `fork.5`, installed; shadowed by the VM codex override | bug report |
| 11 | agy 1.2.14 prompt-box footer idle rule | QL-283 | `origin/master` (fork PR 5) | yes, `fork.5`, live | bug report |
| 12 | Grow-only headless geometry; agy 1.3.5 width and file-access rules | QL-390 | `origin/master` (fork PR 14, `60f78b03`) | yes, fork.8; also included in fork.9 | bug report |
| 13 | Input-ready background tasks in agy and Claude; fork process override | QL-390 | `origin/master` (fork PR 16) | yes, fork.9 on disk; live handoff pending | Claude shell rule already removed upstream; agy bug report |
| 14 | Live-handoff screen recovery and wrapped agy trust | QL-390 | `origin/master` (fork PR 18) | yes, fork.9 on disk; live handoff pending | bug report |
| 15 | Exact Codex shortcuts/warnings footer and conservative menu guards | QL-390 | fork PR 20, this branch | source only; not installed by this PR | bug report |
| 16 | Upstream sync to post-0.9.5 master; agy 1.5.21 background-task idle | QL-850 | `feat/ql-850/upstream-sync` | no | agy bug report |

Entry 16 drops the fork's Codex manifest changes (9, 10 and 15) in favour of
upstream's Codex manifest. The fifteen entries before it comprise thirteen behavioural fixes (1, 2, 3, 5, 6, 9, 10,
11, 12, 13, 14, 15, and the superseded 4), one fork-identity feature (7), and one
test-only commit (8). Entry 13 also carries fork process guidance. The older
"build branch" records predate 2026-10-02; entries 12–15 record PRs 14, 16, 18, and 20.
**`origin/master` is now the build line**: it contains all of `codex/rebase-upstream-2026-09-21` plus fork PRs 2–5,
and `fork.9` is built from its merged QL-390 fixes (see [Installed](#installed)). Fork PR 2
(`139e4d84`, `c4320480`) also changed the agy, opencode and codex manifests. It
has no row of its own; patch 11 builds on its agy rule.

## Why a file date is not evidence

On 2026-09-15 a patch was reported as not running because the installed binary's
date predated the commit. It was running: it had been installed three days before
it was committed. The same day, a patched binary was called "stock" on the
strength of its file date. A date tells you when a binary was built, not what is
in it.

**Record checksums. `shasum -a 256 ~/.local/bin/herdr` is the only honest answer
to "what is running".** And since the rebase, `herdr --version` is not enough
either — see [Version label](#version-label).

## Base

| | |
|---|---|
| Build branch | `origin/master` since 2026-10-02 (`8da755fc`, fork PR 5 merged); `fork.5` = that + bump `85912345` on `build/fork-5-ql-283`. Before: `codex/rebase-upstream-2026-09-21`, tip `9136cc19` (fork.4) |
| Our base | QL-850 branch: upstream `master` `e8d7d970` (2026-11-20, after v0.9.5), merged into fork master `72ec581c`. Installed builds before that: `5a649142` — `chore: approve ain3sh contributor accounts`, upstream `master` of 2026-09-21 |
| Upstream version at base | `0.9.1` in `Cargo.toml` (`956f23ff release: synchronize metadata for v0.9.1`) |
| Upstream since base | `upstream/master` is 31 commits ahead (`d11c0c34`, #4566, fetched 2026-09-26) |
| Previous base | `58271459` (#3925), upstream 0.9.0 — everything up to `fork.4` on the M6 host |
| `origin/master` | `8da755fc` (2026-10-02): the build line, same base `5a649142`. It was a stale upstream mirror (`32503f81`, #4148) until fork PRs started targeting it |

Upstream's `v0.9.1` tag (`065ef9d6`) is not an ancestor of our base: upstream cuts
stable tags off-branch and merges the release metadata back. Our base is upstream
`master` *after* that merge-back, so it is 0.9.1 plus 37 later master commits
(including `fix: preserve session layouts across shutdown and restore failures
(#4400)` and the navigator perf work). Describe it as "upstream master
2026-09-21", not "0.9.1".

`upstream/master` as a remote-tracking ref in a local clone goes stale. Run
`git fetch upstream` before believing it.

### The 2026-09-21 rebase

The fork was rebased from `58271459` onto `5a649142` on 2026-09-21 (branch named
`codex/…`, so presumably a Codex session). No written decision record exists in
the repo; the 2026-09-15 "stay put" decision in [Base decision](#base-decision)
was superseded in practice by this rebase. Pre-rebase state is preserved on
`origin` as `backup/pre-rebase-2026-09-21` (`8d0446a3`), identical to
`m1-local-master`.

What the rebase changed, found by `git cherry` / `git range-diff` against the
backup:

- **Clean replays:** patches 1, 2, 3, 7, and patch 5's permission-prompt half
  and patch 6 (new SHAs, same diff content).
- **`c149faad` (remove `AGENTS.md` and `.agents/skills`) was dropped.** Both are
  back in the tree. The fork no longer carries that cleanup; upstream's
  `AGENTS.md` is present again.
- **The agy manifest tests were dropped.** Patch 5's trust-dialog test, the
  permission-prompt tests, and patch 6's six targeted tests no longer exist in
  `src/`. That matches upstream's current rule in `CLAUDE.md` ("do not add
  tests that classify captured or invented CLI screens against bundled agent
  rules"). Patch 8 replaced them with synthetic engine tests. Consequence: the
  "revert-and-fail" proofs described under patches 5 and 6 were true for the
  old base and **cannot be rerun on the build branch**; the rules are now
  guarded only by live smoke tests.
- **`FORK.md` itself** was replayed as-is, so until this audit it still
  described the old base.

## Check upstream before writing a patch

**Standing policy.** Kyle, 2026-09-15: *"if we run into any issues with things
like idle states, we can know to check upstream for fixes before we roll our
own."*

Any bug we hit may already be fixed in commits we have not taken. That makes
"search upstream" the **first** step of a Herdr debugging session, not a
postscript after the patch is written. It applies most to agent state
detection — idle, done, blocked, focus, hook authority — which is where our
patches cluster and where upstream is most active.

```sh
git fetch upstream
git log --oneline 5a649142..upstream/master -- src/app src/detect src/terminal src/server
git log --oneline 5a649142..upstream/master --grep=idle --grep=agent --grep=detect -i
```

Two upstream commits since our base touch exactly the files our patches live in,
and must be read before the next rebase:

- `28360107` `fix: distinguish agent completion from startup and session changes
  (#4457)` — 364 lines in `src/app/actions.rs`, 49 in `src/server/headless.rs`.
  That is patches 2 and 3's territory. It may fix, overlap, or conflict with #55.
- `9c96f7dd` `fix: avoid inferring codex idle from terminal output (#4563)` — the
  engine change the VM's codex override (below) is waiting for.

Finding a fix upstream does not mean adopting the base. Cherry-picking one commit
is usually cheaper than a full rebase. Record what you searched in the issue,
including a negative result.

## Patches

SHAs are on the build branch. The pre-rebase SHA (on `backup/pre-rebase-2026-09-21`
and `fork/master`) follows in brackets, because older notes and Quest Log comments
cite those.

### 1. Alternate-screen read truncation — Quest Log #14

`618ef5c3` [was `05d2b867`] · `src/server/alt_screen_read.rs` · branch
`fix/alt-screen-read-truncated-fallback` (`88dc2ea7`, same patch-id, old base)

A `pane read` / `agent read` that asked for more history than fits on screen could
silently return *less* than a smaller request would, labelled complete. The
alternate-screen scroll capture (added upstream in 0.8.0) did not honour the
`truncated: true` contract (added in 0.6.4) on any of its fallback paths.

Three parts: `complete_fallback` rewrites the response with `truncated: true`
instead of forwarding the pre-scroll passive snapshot verbatim; an `Unaligned`
harvest frame keeps the rows already merged from aligned frames rather than
discarding the whole read; and `next_harvest_events` shrinks the wheel batch once
a batch scrolls close to a full page, preserving enough overlap for
`merge_scrolled_up` to align successive frames.

- **On build branch:** yes.
- **Upstream base it applies to:** `5a649142`. Upstream has not touched
  `alt_screen_read.rs` since.
- **Installed:** yes (VM, and M6 host since 2026-09-11 per the old record).
- **Upstream:** a bug report would be legitimate — the `truncated` contract is
  upstream's own. #14 was cancelled as an upstream *report*, not as a fix.
- **Not verified live:** the adaptive batch size against a real Claude Code pane.

### 2. Completion event suppressed by pane focus — Quest Log #55

`489e17b2` [was `29bab18e`] · `src/app/actions.rs` · branch
`fix/emit-done-regardless-of-pane-focus` (`29bab18e`, merged)

A turn that ended while its pane was the focused active tab reported `idle`
instead of `done`, so no API event and no plugin hook ever learned the session had
finished. Reproduced on demand: done event in ~11s unfocused, absent after 2.5
minutes focused. Affected every harness.

`pane.seen == false` is the only thing that turns `AgentState::Idle` into
`AgentStatus::Done`, and it was being set from a predicate that guesses whether a
human is looking at the pane. Completion is now latched unconditionally. Sound and
toast suppression is untouched and still focus-driven.

**This patch alone did not fix #55.** It was necessary but not sufficient; see
patch 3. Installing it and declaring the bug fixed, on the strength of passing
tests and a code-reading argument, was wrong — a live test disproved it in about
thirty seconds.

- **On build branch:** yes.
- **Upstream base it applies to:** `5a649142`. **Next rebase will collide with
  upstream `28360107` (#4457).**
- **Installed:** yes.
- **Upstream:** no. For a human-facing multiplexer, staying quiet about a pane
  the human is watching is a defensible product choice. It is wrong for us
  because our consumer is a program that is never watching.

### 3. Completion erased by a focused client — Quest Log #55

`1673030a` [was `65a92729`] · `src/server/headless.rs` · branch
`fix/completion-latch-erased-by-focused-client` (`65a92729`, merged)

The other half of #55, and the half that actually made the symptom.
`sync_foreground_client_state` called `mark_active_tab_seen()` on **every**
client-state sync while the outer terminal reported focus. That is an ambient
condition, not a user action, and it sets `pane.seen = true` — erasing the
completion moments after patch 2 latched it.

Event-level tests passed while the bug was live because **a hook does not read
status from the event payload.** The plugin context, `session.snapshot` and
`session_list` all re-derive from current pane state, so all of them read `idle`.

Acknowledgement now follows an actual user action (`handle_pane_focus`,
`focus_agent_target`); merely having a focused client attached no longer does.

- **On build branch:** yes, with its regression tests
  (`focused_client_sync_does_not_erase_a_completion` and friends in
  `src/server/headless/tests/mod.rs`).
- **Upstream base it applies to:** `5a649142`. Same #4457 collision warning as
  patch 2.
- **Installed:** yes.
- **Upstream:** no. Same reasoning as patch 2.
- **Known consequence:** a human sitting on a focused pane sees the done marker
  persist until they navigate.
- **Not verified on the fleet:** the acceptance test is still outstanding —
  attach a shell, focus a pane, send a session a one-line question, and the done
  event should reach Ace within about ten seconds. #55 stays open until it is.

### 4. Completion suppressed when no client attached — superseded

Branch `fix/done-suppressed-when-no-client-attached` (`6a46ebed`, on `origin`,
based on the old `58271459`) · **not merged, and the recommendation is not to
merge it.**

The earlier, narrower fix for #55: `outer_terminal_focus` defaults to `None` and
`None != Some(false)`, so with nothing attached Herdr concluded a human was
watching. It adds an `outer_terminal_attached` bool to the predicate.

Patches 2 and 3 supersede it by removing the predicate from the completion path
altogether. What remains is a behavioural change to sound and toast state while
detached, never exercised against a running server, and it conflicts with patch
2 exactly where patch 2 deleted the lines it edits. Kept as the record of that
investigation. It has not been rebased and should not be.

- **Upstream:** no.

### 5. Antigravity reports a false state on its two modals — Quest Log #104

`bbee2342` [was `832d3ebc`], `a84932a7` [was `998e7823`] ·
`src/detect/manifests/antigravity.toml`

Manifest-only: detection rules, no engine change.

**Permission dialog.** The bundled `permission_prompt` rule required the literal
`edit command`; agy 1.2.5 renders `ctrl+g edit/expand command`, and `contains` is
an AND, so the rule never matched and a pane sitting on an unanswered question
reported `idle` / `done`. Replaced with `tab amend` plus a bounded same-line regex
`(?i)\bedit\b[^\n]{0,32}\bcommand\b`.

**Startup trust dialog.** *"Do you trust the contents of this project?"* had no
rule, so it fell through to `default_known_agent_idle_fallback`. Added
`folder_trust_dialog`: `state = "blocked"`, `visible_blocker = true`, gated on
the question and then on the option list, same shape as
`qwen:folder_trust_dialog` and `codex:trust_directory`.

The manifest `version` is bumped on each change, which is load-bearing: a cached
remote manifest wins unless it is strictly older than the bundled one.

- **On build branch:** yes (tests dropped in the rebase; see above).
- **Upstream base it applies to:** `5a649142`. Upstream has not changed
  `antigravity.toml` since.
- **Installed and live on the VM:** `herdr server agent-manifests --json` reports
  `agy bundled 2026.09.17.3`; the cached remote `agy.toml` is `2026.06.24.1`, older,
  so ours wins.
- **Upstream:** worth a bug report — manifest wording drift is upstream's to
  track, and neither rule is fork-specific.
- **Verified live on the M6 host** on 2026-09-17 against a natural dialog
  (`blocked` / `permission_prompt` / `visible_blocker=true`, Earshot agreeing).

### 6. Antigravity prompt box falls through to unknown idle — Quest Log #104

`90095251` [was `454adb1d`] · `src/detect/manifests/antigravity.toml`

agy's empty prompt box (`>` framed by two rules) had no idle rule, so it fell
through to the fallback — `visible_idle: false`, `matched_rule: null` — and
automation that refuses to type into an unconfirmed idle (Earshot) was stuck.
Added `live_prompt_box`: priority 50, `bottom_non_empty_lines(10)`, an anchored
`\z` regex requiring the empty prompt framed by both rules at the foot of the
region, and not-gates vetoing spinners, background-task lines, the permission
dialog and the trust dialog. Manifest `2026.09.17.3`.

- **On build branch:** yes (its six tests dropped in the rebase).
- **Upstream base it applies to:** `5a649142`.
- **Installed and live on the VM** (same manifest check as patch 5).
- **Upstream:** worth a bug report, same reasoning as patch 5.
- **Not verified live:** no record of a real agy prompt box read through a
  server serving this rule. Do that before calling #104's idle half done.

#### QL-390: Antigravity CLI 1.3.5 mode placeholders (2026-10-15)

The 1.3.5 composer now shows `Auto mode: edits & safe commands auto-approved`,
`Plan mode: research & plan only`, or `Accept-edits mode: file edits auto-approved`,
each followed by `(shift+tab to cycle)`. The default mode still has an empty
`>` line. `live_prompt_box` accepts those three exact alternatives plus the
empty prompt; the frame, footer anchor, and all 20 existing not-gates remain
unchanged. Bundled and published manifests move together to `2026.10.15.1`.

Upstream was fetched and checked first at `916fcf8d`: the only post-base agy
manifest change, `fabcab10` (#4959), has no `live_prompt_box` or placeholder fix.
No cherry-pick applies. This branch starts from `origin/master` at `433b80da`.

Live 1.3.5 detection-buffer reads in a disposable headless session reproduced
Auto's old fallback (`matched_rule: null`, `visible_idle: false`). After isolated
hot reload, Auto, Plan, Accept-edits, and the empty mode all selected
`live_prompt_box` with `visible_idle: true`. A Gemini 3.8 Flash / low probe
(`Reply with exactly QL-390-OK. Do not use tools.`) selected
`cancel_footer_working` during the turn and returned to `live_prompt_box`.
The startup trust dialog selected `folder_trust_dialog` / blocked.
Evidence is under `/private/tmp/ql-390-repro/`; no global override was changed.
The newly built `target/release/herdr` was then tested without the override:
manifest source `bundled`, version `2026.10.15.1`, all four modes idle via
`live_prompt_box`, and the same working/idle transition. Release SHA-256:
`3e49c84f5a5a69d457b19e950fb85253e15c68570199f15689db07cf06c6fd8c`.

Validation: 3,536 nextest tests passed, six skipped, and one existing fork-version
assertion failed (`ping_over_socket_returns_version` expects Cargo's `0.9.1`,
but the server reports `0.9.1+fork.5`). Both that test and `build_info.rs` are
identical to `origin/master`. All 144 maintenance tests, manifest catalog
validation, and `cargo fmt --check` passed. `just` is unavailable on this guest.

The installed binary and main server were left untouched. This is a source
patch only; Kyle cuts fork.7 and performs live handoff when installing.

### 7. `+fork.N` version label — Quest Log #86

`c345b7c0` [was `1ad17cb6`] · `src/build_info.rs`, `src/release_notes.rs`,
`src/product_announcements.rs` · plus one `chore: bump fork build to fork.N`
commit per installed build (`dc7c46d5` fork.2, `c90926fa` fork.3, `76a4996d`
fork.4).

See [Version label](#version-label). **Upstream:** no.

### 8. Synthetic blocker-gate tests — Quest Log #104

`9136cc19` · `src/detect/manifest/tests.rs` (+155 lines, tests only)

Covers composed blocker gates (AND/OR/NOT) with synthetic manifests, in place of
the agy screen tests the rebase dropped. Phase 0 of #104. No behaviour change;
it is in the running binary only in the sense that the binary was built from
this commit. **Upstream:** no (would need to be a solicited contribution).

### 9. Codex 0.158 startup update chooser reads as fallback idle — Quest Log #201

Branch `fix/codex-startup-update-201`, off `76a0da21` · `src/detect/manifests/codex.toml`,
`distribution/agent-detection/codex.toml`, `src/detect/manifest/tests.rs`

Codex 0.158 reworded its startup update chooser: `Update available! A -> B` became
`Update available · A → B`, and `Press enter to continue` became
`enter continue · esc skip`. `startup_update` required both old literals, so the
new chooser matched nothing and fell back to `default_known_agent_idle_fallback`.
The rule now accepts either header and either footer; `Update now`,
`Skip until next version` and a footer that ends the region are still required.
Manifest `2026.09.28.1`. Checked offline with `agent explain --file` (isolated
`XDG_*` dirs) against the exact 0.157.1 → 0.158.0 screen, both old layouts, and
negatives. The new synthetic test covers the conjunctive `regex` list with a final
footer alternative.

- **Not installed.** The VM's `codex.toml` override (see
  [VM codex override](#loose-ends)) still has the old rule and shadows the bundled
  manifest, so installing a build is not enough: the override's `startup_update`
  needs the same edit, followed by `herdr server reload-agent-manifests`.
- **Upstream:** bug report (upstream's `startup_update` has the same literals).

### 10. Codex queued questions during Working — Quest Log #239

Branch `fix/codex-queued-question`, based on the fetched build branch
`origin/codex/rebase-upstream-2026-09-21` at `76a0da21` (2026-09-30).
Bundled and published Codex manifests move together to `2026.09.30.1`.

Codex 0.159.0 marks its OSC title `Action Required` whenever an async question
is unanswered, even while its screen still shows `Working (1m 13s • esc to interrupt)` with
`Queued follow-up inputs`, `? 1 question`, and `shift+← to answer`. The existing
OSC blocker outranks all screen-working rules. This emits a false blocked state
to Earshot and produces an unnecessary Pocket Ace session card.

A higher-priority screen rule requires a live elapsed-time status followed by
the queued-input section and a collapsed question count, with no later response
marker. It permits remapped or absent answer/interrupt hints. Real permission
and synchronous question controls veto the exception (including the approval
strings `would you like to`, `do you want to`, `[y/n]`, `yes (y)`, `yes, proceed`,
`esc to cancel`, `enter to select`, `enter to submit`); an unanswered question
without that live working evidence retains normal blocked detection.

Rendering checked against the installed CLI's source tag `rust-v0.159.0`, commit
`687a119f0fcaace47e1f1abcc77cec6c813fd6da`: `bottom_pane/questions.rs` renders
the collapsed count independently of task status; `terminal_title_requires_action`
in `bottom_pane/mod.rs` includes every unanswered async question. Turn completion
and failure recover drafts and clear pending questions (`chatwidget/protocol.rs`,
`bottom_pane/async_questions/state.rs`), so a normal completed turn does not leave
an idle unanswered async-question queue. Synchronous request-user-input dialogs
remain blockers.

The requested fork fixture lives in `src/detect/fixtures/` and tests both manifest
copies against empty, static, spinner, and both blinking Action Required titles.
It checks CRLF, plural counts/countdowns, remapped/absent hints, dynamic activity
labels, stale status, and genuine blockers. This is the explicit #239 exception
to upstream's synthetic-only screen-test convention. No live question was issued.

Validation: the fixture failed before the change with `Blocked` for the Action
Required title, then passed with the new rules. All 97 detection tests, 13
manifest-validator tests, catalog validation, formatting, and Clippy passed.
`just maintenance-test` also passed (144 Python tests and 5 Bun tests).
`just check` stopped at the existing `ping_over_socket_returns_version` assertion:
it expects the package version `0.9.1`, while this fork reports `0.9.1+fork.4`.
Neither the ping test nor version code changed in this patch; the full suite
and later check stages were not completed.

- **On build branch:** no; local fix branch only, not pushed or installed.
- **Upstream searched:** fetched `upstream/master` at `331775c3`; reviewed Codex
  manifest and detection history since `5a649142`, including #4495 and #4563.
  Neither fixes the queued-question OSC title precedence.
- **Deployment:** integrate the local commit into the build branch, build with
  Zig 0.16 (`cargo build --release --locked`), and follow Installing below.
  Bump the next installed fork build and record its source/digests separately.
  This VM's existing local `codex.toml` override still shadows bundled/remote
  rules; Kyle must deliberately update it to this manifest or retire it before
  the change can take effect. It was left untouched by this patch.
- **Restart:** Kyle performs `groundctl stop herdr` then `groundctl start herdr`;
  replacing the binary alone does not change the running server.
- **Upstream:** a reproducible bug report may be appropriate; no upstream PR.

### 11. agy 1.2.14 prompt-box footer reads as unknown — QL-283

Branch `feat/agy-idle-1-2-14`, based on `origin/master` at `6caa9cd0`
(2026-10-02). `origin/master` now contains the whole build branch
(`origin/codex/rebase-upstream-2026-09-21` at `76a0da21`) plus fork PRs 3 and 4,
so it is no longer the stale mirror the Base table describes, and fork PRs
target it. Bundled and published agy manifests move together to `2026.10.02.1`.

Antigravity CLI 1.2.14 draws a status line under the prompt box:
`? for shortcuts` at the left, the model (`Gemini 3.8 Flash · high`) at the
right. `live_prompt_box` (patch 6) was anchored with `\z` to the bottom rule,
so the 1.2.14 idle screen matched nothing and fell back to
`default_known_agent_idle_fallback`. Earshot then reported agy panes as
`unclassified-screen` and refused to brief them. The rule now allows at most
one footer line, and only one starting `? for shortcuts`. Older screens that
end at the rule still match. Any other footer, typed prompt text, or output
below the box still falls back.

The looser anchor carries more vetoes (QL-22's caveat). The changelog
shipped inside the 1.2.14 binary says approval prompts now name the action,
"for example `Run this command?`, `Allow access to this URL?`, or `Allow
calling this tool?`". Those titles, `Approve this action?`, `Send input to this
task?`, their option labels (`yes, allow`, `no, deny`, `yes, accept this
change`, `yes, send input`), the dialog hint `enter confirm`, and `esc to
cancel` now veto idle. They veto idle anywhere in the detection snapshot, even
when a dialog is drawn above a live prompt box.

Evidence. Real captures, with the account email replaced by `user@example.com`:
- the 1.2.14 idle screen and 1.2.14 trust dialog, read 2026-10-02 from a
  throwaway named session (`herdr agent read --source detection`) with no
  prompt sent;
- the permission dialog from the Q22 report (2026-09-12);
- agy 1.2.1 idle and working screens from Earshot's prompt-signature fixtures.

On the 1.2.14 idle capture, the installed fork.4 server reported
`default_known_agent_idle_fallback` with every rule unmatched. The debug build's
`agent explain --file` reports `live_prompt_box`, `visible_idle: true`, and
still reports the trust dialog as `folder_trust_dialog` / blocked. These
fixtures in `src/detect/fixtures/` are QL-283's explicit exception to
upstream's synthetic-only screen-test convention, as with patch 10.

Gaps. No 1.2.14 working screen or approval dialog was captured, because that
would mean running a turn on Kyle's quota. The 1.2.14 working cases are the
1.2.1 spinner placed above the 1.2.14 box. The URL, tool and action dialog cases
are synthetic, built from the changelog's titles and the binary's option
strings. Those dialogs may still have no *blocked* rule. If
`permission_prompt` does not match them, they fall back to unknown idle
(`visible_idle: false`), which Earshot does not brief. They never read as
visible idle.

- **On build branch:** yes; merged to `origin/master` as fork PR 5 (`8da755fc`).
- **Installed:** yes, in `fork.5` on the guest, 2026-10-02 (see
  [Installed](#installed)). This VM has no local `agy.toml` override, and its
  cached remote `agy.toml` is `2026.06.24.1`, which is older, so the bundled
  rule serves with no override work.
- **Verified live, 2026-10-02:** with the server reporting `0.9.1+fork.5`, a
  fresh agy 1.2.14 session read as answerable at its prompt, then as blocked on
  a permission prompt. Both correct.
- **Upstream:** bug report, same reasoning as patches 5 and 6.

### 12. Grow-only headless geometry and agy 1.3.5 controls — QL-390

[Fork PR 14](https://github.com/Skylled/herdr/pull/14), merged as `60f78b03`,
contains `3d8784de` (agy rules) and `f6c3bd61` (headless geometry).
Detached/headless sessions retain their existing geometry and grow for larger
clients instead of shrinking to a narrow fallback. The agy idle rule accepts
width-truncated Auto, Plan, and Accept-edits placeholders. Its new file-access
blocker requires the access question and both actionable Yes/No options, so an
`esc to cancel` footer alone remains working rather than blocked. Bundled and
published agy manifests advance together to `2026.10.15.2`.

The PR includes narrow/wide captures and deterministic headless geometry tests.
This entry records merged source; it does not establish which installed binary
contains the patch or authorize a build, install, or live handoff.

### 13. Input-ready background work and fork workflow — QL-390

[Fork PR 16](https://github.com/Skylled/herdr/pull/16) updates agy's bundled and
published manifest to `2026.10.15.3`: a completed turn can retain timestamped
running-task rows between composer separators, optionally followed by the
collapsed `↓ N more` summary. These screens accept input and now match visible
idle. Spinner/cancel vetoes and blocked dialog rules remain unchanged.

Claude's bundled and published manifest advances to `2026.10.15.1`, removing
`background_shells_working`. A completion summary such as `✻ Cogitated for 2s ·
done 1:21 PM · 1 shell still running`, or the status-bar `1 shell`, describes
background work rather than an active turn. Title spinners, live-turn signals,
background-agent/MCP-task rules, and blocked rules remain. The upstream remote
Claude manifest `2026.10.11.1` already removes the shell-only rule; this focused
patch preserves the fork's other dialog rules.

This intentionally reverses QL-321's deliberate decision to report a completed
turn as working while background shells linger. Claude queues typed input while
busy, so sending the next message does not interrupt a running shell or lose the
input. Once the foreground turn has finished, the input-ready composer is the
right signal for Earshot; a lingering shell count must not indefinitely block
that next message. Active foreground turns still match the higher-priority
working signals, and permission dialogs still block input.

Live smoke on installed Herdr `0.9.1+fork.8`, agy `1.3.5` (Gemini 3.8 Flash Low),
and Claude Code `2.1.300` (Haiku 5.5 Low) used disposable named sessions and
isolated config/state. Agy passed ordinary idle, one/two background rows,
collapsed rows, a 41-column truncated Plan composer, active spinner/cancel,
folder trust, and command permission states. Claude's `sleep 120 & wait` with
`run_in_background=true` kept the shell alive: the old bundled rule reproduced
working after completion; hot reload changed the same screen to visible idle,
and a subsequent foreground turn still matched working. A bare `sleep 120 &`
exits its parent shell immediately, so the additional `wait` is needed to retain
a Claude background shell. No captured-agent classifier tests were added.

`AGENTS.override.md` owns fork process rules independently of upstream
`AGENTS.md`. Installed Codex `0.162.1`'s local `debug prompt-input` confirmed it
selects the override instead of automatically loading the root AGENTS.md; the
override explicitly requires reading upstream engineering guidance. The root
`CLAUDE.md -> AGENTS.md` symlink is unchanged. A fork-owned `.claude/CLAUDE.md`
imports `@../AGENTS.override.md`; Claude Code `2.1.300`'s startup debug log
confirmed root instructions, that file, and the imported override load in order.

Antigravity `1.3.5`'s embedded rule guide identifies both `AGENTS.md` and
`GEMINI.md` as automatically discovered directory rules; `AGENTS.override.md`
is not a discovered filename. The fork-owned `GEMINI.md` therefore directs agy
to read upstream AGENTS.md first and the shared process override second. The
local `/context` check ran without a model turn (zero user-message/response
tokens); it reports usage, not loaded rule paths, so rule-file discovery is
verified against the installed guide rather than a model's self-report.

Validation: 3,548 Rust tests passed (six skipped), native formatting/clippy,
maintenance, integration, architecture, documentation, and manifest/catalog
checks. Windows cross-lint is optional here because the SDK configuration is
absent; no SDK was downloaded. Temporary detection overrides and disposable
sessions were cleaned up. PR 16 did not build, install, or hand off Herdr; its
changes are included in fork.9 below.

### 14. Live-handoff screen recovery and wrapped agy trust — QL-390

Fork PR 18 (merge `b053c92f`) carries the handoff and trust-dialog fixes.
Live handoff now replays up to 8 KiB of recent primary-screen ANSI even for a
pane with persisted agent-session metadata. The old exclusion could keep its
process alive but leave `agent read --source visible` empty. The importer queues
one app-safe resize nudge after committed ownership, without waiting for a TUI;
normal client geometry changes use ordinary resizing. Nudge requests carry no
caller-captured size: the PTY actor uses its last successfully applied geometry,
so a concurrent or already-drained client resize cannot be reverted.

Handoff does not transfer complete emulator state or full scrollback. Alternate
screens depend on the application redrawing after resize/SIGWINCH. Earlier real
Claude Code 2.1.300, Codex 0.162.1 and agy 1.3.5 disposable-session handoffs kept
idle composers and wrapped unsent drafts intact; subsequent cursor edits worked.
These captures predate the final actor-local geometry refinement, which has
real-PTY tests for both resize orderings and full-suite coverage. No live server
was handed off for those tests.

The real agy 1.3.5 trust question wraps at 28 columns. Its question and trust/exit
option gates now allow whitespace between wrapped words; the dialog is blocked
at 28 and 56 columns while the ordinary composer remains idle. The bundled and
published agy manifests are both `2026.10.15.4` and retain PR 16's background-task
idle rules. Claude's PR 16 shell-only working-rule removal is also included.
Private protocol remains 22. These patches are installed on disk in fork.9;
server adoption remains Kyle's separate live-handoff step.

### 15. Exact Codex shortcuts/warnings footer — QL-390

[Fork PR 20](https://github.com/Skylled/herdr/pull/20), round 3, advances both
Codex manifests to `2026.10.16.1`. After the empty composer and a nonempty
model/cwd footer, only an optional `? for shortcuts` line is allowed. Its only
optional suffix is `⚠ N warning(s) · f2 to view`, followed by horizontal
whitespace. Arbitrary continuation lines, extra output, bare separators, and
unrecognized shortcut tails are rejected. Unsupported wrapping stays unknown;
the old hand-split "60-col captures" were not real captures and are removed.

Numbered two-option Yes/No menus, three-option exec approvals (Yes, proceed /
Yes, and don't ask again / No), and picker navigation controls block input only
when those options or controls end the detection buffer, including the live
`enter select · esc back` footer. Transcript lists and full-line key hints
above a live composer or working timer do not trigger this menu guard.
Existing composer dialog gates accept line-wrapped wording and the newer update
heading. Bare transcript mentions of `[Pasted text` no longer veto idle.
An unrecognized empty-composer layout returns Unknown before the retained OSC
idle title can bypass a failed screen match. The global known-agent Idle
fallback is unchanged: Earshot's `session-answer.ts` explicitly refuses
`default_known_agent_idle_fallback`, and `session-list.ts` demotes it to unknown.

Upstream was fetched on 2026-10-16 (`143bf5fd`). Its latest Codex manifest
(`2026.10.11.1`) handles the update chooser but has no fix for this footer.
Tests cover both manifest copies, warning counts 1/2/10/123, CRLF, extra output
at multiple indentations, malformed tails, real-shaped dialogs, and OSC-title
bypass. QL-390 explicitly requests these bundled-screen regression tests.

Live smoke used installed Herdr `0.9.1+fork.9` and Codex `0.162.1` in disposable
session `ql390-r3-0055`, with isolated config/state and manifest hot reload.
The initial composer matched visible Idle. The real review picker initially
matched OSC Idle; after the guard it matched visible Blocked, then returned to
visible Idle on dismissal. Detection text, ANSI, and explain evidence is under
`/private/tmp/ql390-r3/`. No model turn was submitted: working/background and
warning-summary variants are regression inputs, not newly observed live states.
The isolated override and temporary session are removed after validation; the
pre-existing global Codex override is untouched. No build, installation, or
live handoff is claimed here.

Round 4 (Claude review) adds end-of-buffer anchors to the menu guard, removes
unverified dialog-above-composer fixtures, and covers transcript Yes/No lists
and bare navigation hints in both Idle and Working states. The exec-approval
fixtures use Codex's three options, including a selected second or third option;
two-option cases are explicitly synthetic alternatives. The remaining
`esc dismiss` and `q to quit` composer vetoes now tolerate wrapped whitespace.
Repeated hot-reload smoke with the same versions verified Idle → review picker
Blocked → Idle; evidence is under `/private/tmp/ql390-r4/`. The disposable
session and its isolated override were removed.

Round 5 adds idle-only vetoes for `yes, proceed` (including wrapped whitespace)
and selected numbered-option lines. Unverified menus above the composer now
fall to Unknown rather than Idle or Blocked. Ordinary prose Yes/No lists and
key hints still allow Idle; literal approval wording is conservatively Unknown
even in quoted history. The same approval text does not override a live working
timer. Tests cover two- and three-option layouts, CRLF, and retained idle titles.
Isolated hot reload again preserved Idle → review picker Blocked → Idle on
Herdr `0.9.1+fork.9` / Codex `0.162.1`; evidence is under
`/private/tmp/ql390-r5/`. The temporary session and override were removed.

**Deployment follow-up:** the guest override at
`~/.config/herdr/agent-detection/codex.toml` (`2026.09.30.1`) shadows the bundled
Codex manifest. Installing this source alone will not activate the new rules:
the override must be updated or retired and manifests reloaded as a separate
deployment action. This PR leaves that file untouched.

### 16. Upstream sync to post-0.9.5 master — QL-850

Merges upstream `master` `e8d7d970` (#6107, 2026-11-20, after v0.9.5) into fork
`master` `72ec581c`. Upstream had 168 commits since the shared base
`5a649142`; the fork carried 97 (64 of them process bookkeeping).

Runtime conflicts were mechanical. Fork decisions kept on top of upstream:

- **Handoff redraw nudge.** Upstream defers its post-handoff nudge until the
  first client attaches (`pending_handoff_repaint_nudge`). Earshot is API-only
  and may never attach, so the fork keeps nudging once as soon as ownership
  commits (patch 14) and drops upstream's deferred flag.
- **Handoff history replay.** Takes upstream's handoff `agent_state` and keeps
  the fork's unconditional primary-screen replay for agents with a persisted
  session identity (patch 14).
- **Focus acknowledgement.** Keeps patch 3 (an ambient focused client does not
  mark the active tab seen); adopts upstream's `set_host_terminal_state`.
- **Detached split sizing.** Adopts upstream #4873: a pane split off while no
  client is attached starts at its layout allocation. The source terminal still
  keeps its grown size (patch 12's no-shrink rule). Earshot starts agents in new
  tabs, which still get the full headless size.

Manifests:

- **Codex:** upstream's manifest replaces the fork's (patches 9, 10, 15
  dropped by Kyle's decision; Codex is not in active use). The guest's local
  `codex.toml` override still shadows either version.
- **Claude:** three-way merge; keeps the fork's rules and gains upstream's
  `live_blocked_form_named_session` (#5192). Version `2026.12.01.1`.
- **agy:** the fork's manifest is kept, rule by rule, against upstream's
  `2026.10.05.1`, with one fix. Version `2026.12.01.1`.

agy comparison, live agy `1.5.21` (Gemini 4 Neon, low effort) in a disposable
named session on the guest, plus every checked-in agy fixture (1.2.1–1.3.5 and
QL-416), classified offline by `herdr agent explain --file` with one debug build
per manifest:

| Fork rule | Upstream rule | Verdict |
|---|---|---|
| `live_prompt_box` (positive idle) | none: idle only by `default_known_agent_idle_fallback` | **Fork, different goal.** Earshot never answers a fallback idle; upstream accepts it. Every idle capture, including all four 1.5.21 mode placeholders, is positive idle only with the fork rule. |
| `folder_trust_dialog` | `trust_prompt` | Same goal. Both block on 1.5.21 and every fixture; the fork's also tolerates 28-column word wrap. Fork kept. |
| `permission_controls`, `question_controls` | `permission_prompt`, `question_prompt` | Same goal, same expression (footer controls in the last two lines). Fork kept. |
| `command_/network_/tool_permission_prompt` | `permission_prompt` | Same goal; the fork names the dialog (QL-416). Both block the live 1.5.21 command approval. Fork kept. |
| `file_access_dialog` | none | **Fork better.** Upstream reads the real 1.3.5 file-access dialog as fallback idle. |
| `permission_prompt` (legacy) | `legacy_permission_prompt` | Same goal, different spelling; the fork's tolerates the `edit/expand command` wording change. Fork kept. |
| `cancel_footer_working` | `esc_cancel_footer_working` | Same goal, different spelling. Both match every 1.5.21 working frame, with or without background tasks. Fork kept. |
| `spinner_working` (`whole_recent`) | `spinner_working` (last 12 lines) | Same goal. Identical results on all captures. Fork kept. |
| `background_tasks_working` | none (background work is idle) | **Upstream's goal wins; fork rule removed.** agy 1.5.21 adds `· N task(s) · /tasks` to the input-ready footer, so the fork read a finished turn as working, contradicting patch 13. Upstream reaches only fallback idle. The fork's `live_prompt_box` now matches it as positive idle; active turns with background tasks still match the cancel footer. |

No captured-agent classifier tests were added. The guest's agy settings use
`toolPermission: "always-proceed"`; dialog states were driven with a
session-only `--settings '{"toolPermission":"request-review"}'` in default mode.

Validation is recorded in the QL-850 PR. Not installed.

## Installed

### The guest is where herdr serves Earshot (since D49)

The coding agents and the herdr server that hosts them live in the dev VM, the
**guest** (`Kyles-Virtual-Machine`, arm64). Ace on the host reaches the guest's
API socket through dev-bridge's `-L` forward at `~/.config/herdr/dev.sock` on the
host, and pocket-ace-bridge uses the same forward. The host still runs its own
herdr ([below](#the-m6-host--not-visible-from-here)), but only as a fallback for
fixing prod. **"Installed" in this file means the guest unless it says host.**

How the guest's server runs:

| | |
|---|---|
| Binary | `/Users/kyle/.local/bin/herdr` |
| Supervisor | launchd LaunchAgent `gui/501/dev.skylled.guest.herdr`, plist `/Users/kyle/Library/LaunchAgents/dev.skylled.guest.herdr.plist` |
| Program | `/Users/kyle/.local/bin/herdr server`, `RunAtLoad` + `KeepAlive` true, cwd `/Users/kyle` |
| launchd log | `/Users/kyle/logs/herdr.log` (stdout/stderr) |
| Server log | `/Users/kyle/.config/herdr/herdr-server.log` |
| Sockets | `/Users/kyle/.config/herdr/herdr.sock` (API), `herdr-client.sock` |
| Not | `groundctl`: it does not exist on the guest. It manages the host's services only |

### Current installed: `0.9.1+fork.9` on the guest (QL-390), installed 2026-10-15; live handoff pending

Built in a fresh worktree at
`/Users/kyle/Repos/herdr/.worktrees/herdr-fork-9`, branch
`fix/herdr-fork-9`, from fork master `b053c92fe61effba3463f9468694614fa94b72d4`
(PR 18 merge). This base contains PR 16's agy background-task idle and Claude
shell-done rules, PR 18's wrapped agy trust and handoff redraw fixes, and PR 15's
fork.8 build/install record. No additional upstream commits were adopted.
The only source change from master is the fork build counter, from 8 to 9;
Cargo version remains `0.9.1`.

| | |
|---|---|
| Source commit built and installed | `c19e5201cd42b5c662da50d9150a826f53bb0e74` (`chore: bump fork build to fork.9`) |
| Label / private protocol | `0.9.1+fork.9` / 22 (unchanged from fork.8) |
| Release output | `/Users/kyle/Repos/herdr/.worktrees/herdr-fork-9/target/release/herdr` |
| SHA-256 (release output) | `58111736bbfeab1fcfe8f1421e4b3addc5c9ce3ed09996995022456d42f981f2` |
| SHA-256 (installed file) | `58111736bbfeab1fcfe8f1421e4b3addc5c9ce3ed09996995022456d42f981f2` |
| SHA-1 (release output and installed file) | `47ad28466955b28f937397dd5e3374840aadc141` |
| Installed path / size | `/Users/kyle/.local/bin/herdr`, 21,758,240 bytes |
| Backup | `/Users/kyle/.local/bin/herdr.bak-2026-10-15-fork.8` |
| Backup SHA-256 | `63a14cfaa0b1f528c559441c02b7ee7472210bb3c4ba1e8a842b923766f6fa49` |
| Backup SHA-1 | `e6507a87c0828b092fcb08b05c892bfb8c2504b5` |
| Previous image | Reports `0.9.1+fork.8`; both digests match the fork.8 install record |
| Install | Exclusive dated backup, metadata preserved and digest verified; exclusive `herdr.new` staging, chmod 755, SHA-256 verified, atomic rename and installed digest verification |
| Runtime | Installed CLI reports fork.9; read-only server status still reports `0.9.1+fork.8`, private protocol 22. No stop, restart or live handoff was performed |

Validation: `just build` (`cargo build --release --locked`) succeeded with Zig
0.16.0 from the source commit above. `just check` passed formatting, all-target
Clippy and all 3,551 Rust tests (6 skipped), followed by 144 Python maintenance,
5 release workflow, 6 architecture and 39 integration asset tests. The separate
`just docs-contract-test` passed all 7 documentation tests: 201 non-Rust tests in
total. Scratch copies of just and Bun plus installed Python 3.13 were used.
Windows lint failed as expected because
`~/.local/share/herdr/windows-cross/libc.txt` is absent; no SDK was downloaded
and no Windows validation is claimed. The existing detection overrides were
left untouched. All build/check command sessions finished before completion;
no background agent terminals were started for this install.

**Kyle must run this from a plain SSH shell outside Herdr after review/merge:**

```sh
/Users/kyle/.local/bin/herdr server live-handoff --import-exe /Users/kyle/.local/bin/herdr --expected-version 0.9.1+fork.9 --expected-protocol 22
/Users/kyle/.local/bin/herdr status server
```

Protocol remains 22; there is no protocol change from fork.8. The launchd respawn
caveat in [Installing](#installing) still applies. Fork.8 remains the running
server until Kyle explicitly performs the handoff; fork.9 is installed on disk.

### Historical: `0.9.1+fork.8` on the guest (QL-390), installed 2026-10-15, live by 2026-10-15

Built in a fresh worktree at
`/Users/kyle/Repos/herdr/.claude/worktrees/herdr-fork-8`, branch
`fix/herdr-fork-8`, from fork master
`60f78b03b288a5088d64e6d666f7bfee3ed07fa8` (PR 14 merge). This base contains
PR 13's fork.7 build/install record and PR 14's QL-390 fixes. No additional
upstream commits were adopted. The only source change from this master is the
fork build label.

| | |
|---|---|
| Source commit built and installed | `265c804a5c5186cc976381a4938a18018b8d08b3` (`chore: bump fork build to fork.8`) |
| Label | `0.9.1+fork.8`; Cargo version remains `0.9.1` |
| SHA-256 (release output) | `63a14cfaa0b1f528c559441c02b7ee7472210bb3c4ba1e8a842b923766f6fa49` |
| SHA-256 (installed file) | `63a14cfaa0b1f528c559441c02b7ee7472210bb3c4ba1e8a842b923766f6fa49` |
| SHA-1 (release output and installed file) | `e6507a87c0828b092fcb08b05c892bfb8c2504b5` |
| Installed path / size | `/Users/kyle/.local/bin/herdr`, 21,765,328 bytes |
| Backup | `/Users/kyle/.local/bin/herdr.bak-2026-10-15-fork.7` |
| Backup SHA-256 | `4b679ddbcb1ce0e35398eb358af6d8d77aa4b0cbc05679030b875705b2f0d3fd` |
| Backup SHA-1 | `233468b85020cf41363bf71035988c197dcd85b1` |
| Previous image | Reports `0.9.1+fork.7`; both digests match the fork.7 install record |
| Install | Created a dated backup exclusively (`cp -np`), preserved its metadata and verified its digest; staged release output beside target as `herdr.new`, chmod 755, verified SHA-256, then atomic rename and installed digest verification |
| Runtime | Installed CLI reports fork.8; read-only `herdr status server` still reports `0.9.1+fork.7`, private protocol 22. No stop, restart or live handoff was performed |

Includes everything in fork.7 plus PR 14's QL-390 fixes: the agy 1.3.5 idle
rule matches the invariant mode prefix so placeholders truncated at phone widths
stay idle; File access dialogs are blocked (question, cancel control and
numbered allow/deny entries); and when the last shell client disconnects, each
pane grows to at least its headless layout allocation (default 120×40), width
and height independently, never shrinking a retained larger terminal. Bundled
and published agy manifests are `2026.10.15.2`.

Validation: `cargo build --release --locked` succeeded with Zig 0.16.0.
The full Rust suite (`cargo nextest run --locked --no-fail-fast`, `HERDR_*`
unset) passed all 3,548 tests, with 6 skipped. All 201 remaining tests passed:
144 Python maintenance, 5 release workflow, 6 architecture, 39 integration asset
and 7 documentation tests. Formatting, all-target Clippy (`just lint`'s commands)
and diff checks passed. `just` and Bun are not installed on the guest; the
recipes' commands were run directly with Python 3.13, and temporary scratch
copies of Bun 1.3.14 (the CI pin) and just 1.57.0 (the release workflow test
invokes `just --dry-run`). Windows lint fails as expected: the guest has no
Windows SDK (`~/.local/share/herdr/windows-cross/libc.txt` is missing), so no
Windows validation is claimed. Native validation covers this macOS install. The
existing Codex detection override was left untouched.

**Kyle must run this from a plain SSH shell outside Herdr after review/merge:**

```sh
/Users/kyle/.local/bin/herdr server live-handoff --import-exe /Users/kyle/.local/bin/herdr --expected-version 0.9.1+fork.8 --expected-protocol 22
/Users/kyle/.local/bin/herdr status server
```

Protocol 22 is unchanged from fork.7. The launchd respawn caveat in
[Installing](#installing) still applies. At install time fork.7 was still running.
A subsequent read-only check on 2026-10-15, before the fork.9 install, confirmed
fork.8 serving protocol 22. The recording agent did not perform that handoff.

### Historical: `0.9.1+fork.7` on the guest (QL-390), installed 2026-10-15, live by 2026-10-15

Built in a fresh worktree at
`/Users/kyle/Repos/herdr/.claude/worktrees/herdr-fork-7`, branch
`fix/herdr-fork-7`, from fork master
`9cb52abe804c0bd4f30e3cb7d66280f506330c94` (PR 12 merge). This base contains
PR 11's fork.6 build/install record and PR 12's Antigravity 1.3.5 prompt-rule
fix (QL-390). No additional upstream commits were adopted. The only source
change from this master is the fork build label.

| | |
|---|---|
| Source commit built and installed | `c5175e455c19e1f000faa492490ed5b29c2beccf` (`chore: bump fork build to fork.7`) |
| Label | `0.9.1+fork.7`; Cargo version remains `0.9.1` |
| SHA-256 (release output) | `4b679ddbcb1ce0e35398eb358af6d8d77aa4b0cbc05679030b875705b2f0d3fd` |
| SHA-256 (installed file) | `4b679ddbcb1ce0e35398eb358af6d8d77aa4b0cbc05679030b875705b2f0d3fd` |
| SHA-1 (release output and installed file) | `233468b85020cf41363bf71035988c197dcd85b1` |
| Installed path / size | `/Users/kyle/.local/bin/herdr`, 21,732,096 bytes |
| Backup | `/Users/kyle/.local/bin/herdr.bak-2026-10-15-fork.6` |
| Backup SHA-256 | `1a6aed86b4bbf260d1d9d4506938e6cf7e273828f9d8414e7c0579705c8172e7` |
| Backup SHA-1 | `a05e627861ce8512c3a4f9bc7795b515c320d989` |
| Previous image | Reports `0.9.1+fork.6`; both digests match the fork.6 install record |
| Install | Created a dated backup exclusively, preserved its metadata and verified its digest; staged release output beside target as `herdr.new`, chmod 755, verified SHA-256, then atomic rename and installed digest verification |
| Runtime | Installed CLI reports fork.7; read-only `herdr status server` still reports `0.9.1+fork.6`, private protocol 22. No stop, restart or live handoff was performed |

Includes everything in fork.6 plus PR 12's QL-390 prompt rule: default empty,
Auto, Plan and Accept-edits prompts are idle, preserving the existing frame,
footer anchor and all 20 vetoes. The live Antigravity 1.3.5 validation is recorded
in the QL-390 patch entry above.

Validation: `cargo build --release --locked` succeeded with Zig 0.16.0.
The full Rust suite (`cargo nextest run --locked --no-fail-fast`) passed all
3,537 tests, with 6 skipped, using elevated access for disposable Unix sockets.
All 201 remaining tests passed: 144 Python maintenance, 5 release workflow,
6 architecture, 39 integration asset and 7 documentation tests. Formatting,
all-target Clippy (`just lint`) and diff checks passed. The existing temporary
just/Bun tools and Python 3.13 were used. The guest still has no Windows SDK;
no Windows validation is claimed. Native validation covers this macOS install.
The existing Codex detection override was left untouched.

**Kyle must run this from a plain SSH shell outside Herdr after review/merge:**

```sh
/Users/kyle/.local/bin/herdr server live-handoff --import-exe /Users/kyle/.local/bin/herdr --expected-version 0.9.1+fork.7 --expected-protocol 22
/Users/kyle/.local/bin/herdr status server
```

Protocol 22 is unchanged from fork.6. The launchd respawn caveat in
[Installing](#installing) still applies. Until Kyle performs the handoff,
fork.6 remains the running server and fork.7 is installed on disk only.

### Historical: `0.9.1+fork.6` on the guest (QL-378), installed 2026-10-14, live 2026-10-15

Built in a fresh worktree at
`/Users/kyle/Repos/herdr/.claude/worktrees/herdr-fork-6`, from fork master
`433b80da20c22b62b45fe3b24b814a0aae76476c`. The rebase branch is an older
ancestor; master is now the fork development line and GitHub default branch.
No additional upstream commits were adopted.

| | |
|---|---|
| Source commit built and installed | `6e06eb672e084263946a80d6dc6810d4a61ec0dd` (`chore: bump fork build to fork.6`) |
| Label | `0.9.1+fork.6`; Cargo version remains `0.9.1` |
| SHA-256 (release output and installed file) | `1a6aed86b4bbf260d1d9d4506938e6cf7e273828f9d8414e7c0579705c8172e7` |
| SHA-1 (release output and installed file) | `a05e627861ce8512c3a4f9bc7795b515c320d989` |
| Backup | `/Users/kyle/.local/bin/herdr.bak-2026-10-14-fork.5` |
| Backup SHA-256 | `bc23aca34514cd8bc286d22a1d5e5e9d1ee90275664b01f2a1456555575c8021` |
| Backup SHA-1 | `a793732739b87d9f1193719e19008d702e7b6e4b` |
| Previous image | Reports `0.9.1+fork.5`, but its digest does not match the QL-283 install record; exact source unverified |
| Install | Preserved dated backup; copied release output beside target as `herdr.new`, chmod 755, verified SHA-256, then atomic rename |
| Runtime | fork.6 went live via live-handoff on 2026-10-15, performed by Kyle. Verified with `herdr status server`: `0.9.1+fork.6`, private protocol 22; CLI version and installed SHA-256 match this record |

Included patches: existing fork patches 1–3, 5–8 and subsequent fork detection
fixes (PRs 2–5 and 7), plus [PR 8](https://github.com/Skylled/herdr/pull/8)
(Muse/codex detection, QL-366), [PR 9](https://github.com/Skylled/herdr/pull/9)
(Antigravity 1.3.3 rules, QL-378), and
[PR 10](https://github.com/Skylled/herdr/pull/10) (fork agent workflow, QL-378).
Patch 4 remains superseded and absent. The build commit also corrects integration
test version assertions to compare API/status identity with the built CLI,
rather than expecting the Cargo version without its fork label.

Validation: `cargo build --release --locked` succeeded with Zig 0.16.0.
`just check` passed formatting, all-target Clippy, 3,537 tests (6 skipped),
144 Python maintenance tests, release workflow tests, architecture tests, and
integration asset tests, then stopped because the guest has no Windows SDK at
`~/.local/share/herdr/windows-cross/libc.txt`. `just docs-contract-test` passed
separately (7 tests). No Windows validation is claimed. Native validation covers
this macOS install; the only runtime change relative to fork master is the label.
Temporary just/Bun tools and the guest's existing Python 3.13 were used; macOS's
Python 3.9 cannot run the maintenance suite's `tomllib` imports.

**Keep `~/.config/herdr/agent-detection/codex.toml`.** Upstream `9c96f7dd`
(#4563) is not an ancestor of master or this build, and its Codex ambiguity
engine change has not been adopted. The override was inspected and left intact.

Guest launch was checked with `launchctl list`, plist inspection and `ps`:
`gui/501/dev.skylled.guest.herdr`, plist
`/Users/kyle/Library/LaunchAgents/dev.skylled.guest.herdr.plist`, runs
`/Users/kyle/.local/bin/herdr server` with KeepAlive and RunAtLoad. The running
process mapped the backed-up file inode 38452873 before the swap.

**Completed by Kyle on 2026-10-15, from outside a Herdr pane:** the live-handoff
procedure preserves pane processes:

```sh
/Users/kyle/.local/bin/herdr server live-handoff --import-exe /Users/kyle/.local/bin/herdr --expected-version 0.9.1+fork.6 --expected-protocol 22
/Users/kyle/.local/bin/herdr status server
```

The launchd respawn caveat in [Installing](#installing) still applies. No server
lifecycle command was run by the recording agent; Kyle performed the handoff.

### Historical: `0.9.1+fork.5` on the guest (QL-283), installed 2026-10-02

Kyle installed it on 2026-10-02 and it is live. QL-283 is closed. The prepared
step-by-step is `/Users/kyle/Repos/herdr-install-steps.md` on the guest. Its
step 3 log (`herdr-install-digests-2026-10-02.txt`) was not written, so the
digests below were taken afterwards, read-only, with `shasum -a 256` and
`shasum -a 1` on the files themselves (2026-10-02, after the install).

| | |
|---|---|
| Built from | `85912345` `chore: bump fork build to fork.5` on `build/fork-5-ql-283`, parent `origin/master` `8da755fc` (fork PR 5 merge) |
| Patches | everything in fork.4 (1, 2, 3, 5, 6, 7, 8) plus fork PR 2's manifest guards, 9, 10, 11 |
| Build | `cargo build --release --locked`, Zig 0.16.0, in `/Users/kyle/Repos/herdr-worktrees/ql-283-fork-5` |
| SHA-256 (build output) | `e338d2ce262b37e8c6ded2ee0d239822e88a9576d9af8b22aaee732b90257ad5` |
| SHA-1 (build output) | `6f0c34941b099d2660e605ca695759d108162cc6` |
| Installed `/Users/kyle/.local/bin/herdr` | SHA-256 `e338d2ce262b37e8c6ded2ee0d239822e88a9576d9af8b22aaee732b90257ad5`, SHA-1 `6f0c34941b099d2660e605ca695759d108162cc6`: identical to the build output. 21732032 bytes, mtime 2026-10-02 17:46:43 EDT |
| Backup of fork.4 | `/Users/kyle/.local/bin/herdr.bak-2026-10-02-fork.4`, SHA-256 `a056c207580511a4fcc81b34f8f63b55ff871a9989d008a2f4be87f70dd0f704`, SHA-1 `82576e4ab8de60193ab437ed919a6cfe8d90a3c6`: identical to the fork.4 record below. 21715520 bytes, mtime preserved (2026-09-24 13:33) |
| Restart method | `launchctl kickstart` of `gui/501/dev.skylled.guest.herdr`, with no live panes, so nothing was lost. **Not** the planned `live-handoff` |
| Server after install | pid 67170, launchd-owned (`state = running`), `/Users/kyle/.local/bin/herdr server`, started 2026-10-02 17:47:05 EDT. Because it was a kickstart, launchd owns the server and there is no post-handoff respawn loop |
| Live check | `session_list` reports `0.9.1+fork.5`. A fresh agy 1.2.14 session read as answerable at its prompt, then as blocked on a permission prompt. Both correct |

**A stop or start of the guest's server ends pane processes.** The kickstart
was safe only because no panes were live. With live panes, use
`herdr server live-handoff` (see [Installing](#installing)); it is the only way
to change binaries and keep pane processes alive.

Checked before install:

- Tests: `cargo nextest run --locked --no-fail-fast --bins` 3405 passed, 6 skipped,
  0 failed. The 8 agy/antigravity tests pass, including patch 11's three.
  `agent_detection_manifest_check.py` is clean. Plain `cargo test --bins` dies
  of SIGPIPE on this VM, as it does on the base (known, see the harness notes).
- Offline, `agent explain --file` on `src/detect/fixtures/agy-1.2.14-idle.txt`:
  fork.4 matches no rule (`visible_idle: false`); fork.5 matches
  `live_prompt_box` (`visible_idle: true`, `2026.10.02.1`). Both builds read
  the 1.2.14 trust dialog and the run-command permission dialog as blocked.
- Live handoff, on a throwaway server (scratch HOME and XDG dirs, own socket):
  fork.4 → fork.5 kept the pane's shell and child pids and the pane took input
  afterwards; fork.5 → fork.4 also kept them; a wrong `--expected-version` was
  refused, and the old server kept serving.

What changes on the guest besides agy, from `herdr server agent-manifests` on
2026-10-02. agy moves from bundled `2026.09.17.3` to bundled `2026.10.02.1`
(the cached remote `2026.06.24.1` is older). **opencode moves from cached
remote `2026.06.10.1` to bundled `2026.09.26.1`** (fork PR 2's readiness rule),
except for hooked opencode panes, which skip manifests. codex stays on the
local override `~/.config/herdr/agent-detection/codex.toml` (`2026.09.30.1`), so
patches 9 and 10 stay shadowed there. Nothing outside `src/detect` differs
from fork.4.

**The host does not need this build for QL-283.** The agy panes Earshot briefs
are in the guest, and only the guest server reads them. The host's herdr is a
different base (`0.9.0+fork.4` when last recorded). Moving it would be a rebase,
not a patch install. That is its own decision, made when the host's fallback
role needs agy detection.

### This VM — `Kyles-Virtual-Machine`, arm64, audited 2026-09-26 (fork.4, superseded by fork.5)

Historical as of 2026-10-02: fork.5 replaced this build. The fork.4 binary
survives as `/Users/kyle/.local/bin/herdr.bak-2026-10-02-fork.4` (same
digests as below), which is the guest's rollback binary.

| | |
|---|---|
| Running process | pid 598, `/Users/kyle/.local/bin/herdr server`, started 2026-09-24 16:42 |
| Process image | `lsof` shows the text segment is inode 422447, which is the current `~/.local/bin/herdr` (not a replaced file) |
| `herdr --version` | `herdr 0.9.1+fork.4` |
| SHA-256 | `a056c207580511a4fcc81b34f8f63b55ff871a9989d008a2f4be87f70dd0f704` |
| SHA-1 | `82576e4ab8de60193ab437ed919a6cfe8d90a3c6` |
| Built from | **`9136cc196bdbd2cf859d4b84f00a9c7506dd2222`** (`codex/rebase-upstream-2026-09-21`) — **established, not inferred** |

How the "built from" was established:

1. `/Users/kyle/Repos/herdr/target/release/herdr` has the same SHA-256 and the
   same mtime (2026-09-24 13:33) as the installed binary.
2. That clone's reflog has exactly one entry: cloned from `Skylled/herdr` at
   2026-09-24 13:31 at `9136cc19`. Nothing else has ever been checked out there,
   and the working tree is clean.
3. **A fresh `cargo build --release --locked` of `9136cc19` into an empty target
   directory on 2026-09-26 produced a byte-identical binary** (same SHA-256).
   That is the proof; 1 and 2 are corroboration.

So the running server has patches 1, 2, 3, 5, 6, 7 and 8, on upstream master
`5a649142`, and not patch 4.

As of the 2026-09-26 audit there were **no** `herdr.bak*` files on this VM (the
fork.5 install added the one above). The digests recorded for the M6 host below
do not describe files on this machine.

Detection state on this VM that is *not* in the binary, and changes behaviour:

- `~/.config/herdr/agent-detection/codex.toml` — a local override (created
  2026-09-25): remote codex `2026.09.23.1` plus `osc_title_idle` from the bundled
  manifest. It shadows both bundled and remote codex, including across upgrades,
  until someone deletes it. Drop it once the build contains upstream `9c96f7dd`
  (#4563) or later.
- Most other agents (claude, opencode, …) run from cached **remote** manifests in
  `~/.local/state/herdr/agent-detection/remote/`, downloaded 2026-09-24 before
  `manifest_check = false` was set on 2026-09-25. The binary's bundled manifests
  are not what classifies those panes. `herdr server agent-manifests --json`
  shows the real source per agent.

### The M6 host — not visible from here

Kyle's M6 host has its own herdr. This audit cannot see it. To record it, run
there and paste the output into this section:

```sh
p=$(ps -axo command | awk '/[h]erdr server/{print $1; exit}'); echo "$p"; "$p" --version; shasum -a 256 "$p"; shasum -a 256 ~/.local/bin/herdr*
```

Then compare the SHA-256 against the table below (and against the VM's
`a056c207…` above — if it matches, the host is on the same build).

### Historical record (M6 host, before the rebase)

Kept because these digests are the only way to identify those binaries. All built
from the old base `58271459` and report `0.9.0[+fork.N]`. **None of these files
exist on the VM.** Whether they still exist on the host is unknown.

| Build | Built from | Patches | SHA-256 |
|---|---|---|---|
| `0.9.0+fork.4` | `6b6d29b2` | 1-3, 5, 6, 7 | `5907fb4c6d2092956f38012215f0068be45052c880ff95de7e9cc78104cefdc5` |
| `0.9.0+fork.3` | `8664b312` | 1-3, 5, 7 | `36b809a0e5ba382572119b7842e6f0d48d9fbd618d7fff62ccac49388e90485f` |
| `0.9.0+fork.2` | `85c3edac` | 1-3, 5 (matcher), 7 | `875e733ee9b43e95469a9d0767ca4528be9e9c04ddf4ec90d9d4e38e0545a52f` |
| `0.9.0+fork.1` | `1ad17cb6` | 1-3, 7 | `6cb85acdaa3c28b2d6ff187a22dd5374500f45edc84fa83eba64cc00270110e6` |
| `0.9.0` (unlabelled) | uncommitted at the time | 1, 2 | `c7e140b218e8d35b77b035a17b688777846f716143b90b5467e1b3b693877d80` |
| `0.9.0` (unlabelled) | uncommitted for 3 days | 1 | `95ab73bf07d57b95e98302a4ce61da087b18a1b59df5aa39313958e39bb2afcb` |
| `0.9.0` stock | upstream `v0.9.0` | none | `32b53df09872628059c789a69f02a6b8e29e14ddf26711421f3463f70c1aef17` |

SHA-1 digests for these are in this file's history (`git show 5f9d5c71:FORK.md`).

> **`shasum` with no `-a` is SHA-1, not SHA-256.** 40 hex characters is SHA-1,
> 64 is SHA-256. If what you get is the wrong length to match, you ran the other
> algorithm — that is not a wrong binary. Write digests in full; a truncated hash
> invites the same mistake.

**An install is not live until the server restarts.** The running process keeps
serving the old image. On this VM that is currently moot: the process started
after the binary was written and maps the current inode.

## Version label

Our builds report **`<upstream>+fork.N`** — upstream's `Cargo.toml` version, then
semver build metadata naming ours. `FORK_BUILD` is a constant in
`src/build_info.rs`; it is `4` on the fork.4 build branch and `5` on
`build/fork-5-ql-283` (`85912345`), bumped for the guest install prepared under
QL-283.

### How fork.N is cut

1. Land the patch commit(s) on the build branch.
2. Build, test, and install (see [Installing](#installing)).
3. In a separate commit, `chore: bump fork build to fork.N`, increment
   `FORK_BUILD` — **only for a build that is actually installed**. Builds that
   are never installed do not get a number.
4. In a `docs: record fork.N as installed` commit, record both digests and the
   source SHA here.

In practice steps 2 and 3 have been done in the other order (bump, build that
commit, install), which is fine as long as the recorded SHA is the bump commit.

### The label no longer identifies a build on its own

**`0.9.1+fork.4` (VM) and `0.9.0+fork.4` (M6 host) are different binaries** with
the same N: the rebase changed the upstream half of the label but did not bump
`FORK_BUILD`, and the VM build was installed without a bump commit or a digest
record. Two consequences:

- `herdr --version` distinguishes 0.9.0 from 0.9.1, but within a base N was
  meant to be unique, and nothing stops a future 0.9.1 build with different
  patches also reporting `fork.4`.
- The VM install broke the "one bump per installed build" rule. This audit is
  its digest record, after the fact.

**Recommendation:** make N monotonic across rebases — the next installed build is
`fork.5` regardless of base — and treat "installed without a bump" as the thing
to avoid. Not changed here: this is a docs-only commit.

### Where the label lives, and why not in Cargo.toml

`FORK_BUILD` must **not** move into `Cargo.toml`. `update::Version::parse` splits
`CARGO_PKG_VERSION` on `.` and requires exactly three integer parts, and
`Version::current()` calls `.expect()` on the result — so a `+fork.N` there panics
the update checker. Keeping `BASE_VERSION` clean means every comparison is
untouched and only the display and API strings carry the label. `build_info` has
a test asserting this; if it fails, do not "fix" it by loosening the assert.

`+` is build metadata, which semver ignores for precedence, so a genuine upstream
release still reads as newer.

Checked before shipping `fork.1`: the update checker uses `BASE_VERSION`; the
protocol handshake only logs `server_version`; handoff compares our own
`version()` on both sides; Earshot reports but never compares it. Release notes
and product announcements are keyed by version string, so they use
`build_info::release_version()` (no label) — otherwise they would reappear on
every startup. If you add another version-keyed store, key it on
`release_version()`.

## Installing

> **Installing requires the running server to switch binaries, and how it
> switches decides whether pane processes live.** This is Kyle's deliberate act,
> not a step an agent performs, least of all from a pane of the server being
> replaced.
>
> - **`herdr server live-handoff` keeps pane processes alive.** The old server
>   passes every pane's PTY to a new server started from `--import-exe`, then
>   exits. Tested fork.4 → fork.5 → fork.4 on 2026-10-02 (see
>   [Installed](#installed)). This is the guest's install method whenever
>   panes are live. (fork.5 itself went in by `launchctl kickstart`, because no
>   panes were live at the time.)
> - **Any stop/start ends pane processes**: `herdr server stop`, SIGTERM,
>   `launchctl kickstart -k`, `groundctl stop`/`start`. herdr saves the
>   session on a graceful exit and, on the next start, restores the layout and
>   resumes agents (`resume_agents_on_restore`, default on), but they are new
>   processes and in-flight turns are lost. herdr's own updater says "stopping
>   the old server will exit its pane processes". An earlier version of this
>   file said panes "survive" `groundctl stop`/`start` on the host. What survived
>   there was most likely the restored session; nobody has re-checked it.
> - **`launchctl bootout` (or anything that SIGKILLs the server) skips the
>   session save.** Do not use it.
>
> If a start cannot take the socket back because an orphaned server still holds
> it, stop the orphan first, confirm the socket cleared, then start.

Build only, safe at any time:

```sh
cargo build --release --locked   # needs Zig 0.16 for the vendored libghostty-vt
just check                       # on the VM: `just` is not installed, and plain cargo test SIGPIPEs;
                                 # use cargo nextest run --locked --no-fail-fast with HERDR_* unset
```

The release build is reproducible for a given commit and checkout path (proved
for `fork.1` and again on the VM for `9136cc19`), so "which commit is this
binary?" can always be answered by rebuilding the candidate and comparing digests.

### On the guest (launchd, live handoff)

The fork.5 install is written out in full, with digest checks and real paths, in
`/Users/kyle/Repos/herdr-install-steps.md`. Its shape:

```sh
# 1. back up what is running, dated, and verify the copy's digest
cp -p ~/.local/bin/herdr ~/.local/bin/herdr.bak-YYYY-MM-DD-fork.N
shasum -a 256 ~/.local/bin/herdr.bak-YYYY-MM-DD-fork.N

# 2. swap atomically: stage beside the target, verify, rename
cp <worktree>/target/release/herdr ~/.local/bin/herdr.new
chmod 755 ~/.local/bin/herdr.new
shasum -a 256 ~/.local/bin/herdr.new
mv -f ~/.local/bin/herdr.new ~/.local/bin/herdr

# 3. record BOTH digests here (SHA-256 and SHA-1)
shasum -a 256 ~/.local/bin/herdr; shasum -a 1 ~/.local/bin/herdr

# 4. hand the live panes to the new binary
herdr server live-handoff --import-exe ~/.local/bin/herdr --expected-version <new version> --expected-protocol 22

# 5. verify: the server, not just the CLI
herdr --version
herdr status server
```

After a handoff the serving process is not launchd's job: it was started with
`setsid` by the old server. When the old pid exits, `KeepAlive` respawns
`herdr server` about every 10 s. Each respawn finds the socket held, writes
`error: herdr server is already running` to `/Users/kyle/logs/herdr.log`, and
exits 1, harmlessly. If the handed-off server dies, the next respawn becomes the
server. To hand ownership back to launchd, run `herdr server stop` from a shell
that is not a herdr pane, at a time when losing pane processes is acceptable.

Rollback: swap the backup in the same way, then `live-handoff` again with
`--expected-version` set to the old version. If a handoff fails, herdr rolls
back by itself: the old server keeps serving with every pane. Put the backup
back on disk so the disk matches what is running.

### On the host (ground-control)

The host's herdr is the ground-control service `herdr` (`groundctl`). Use the
same backup and swap steps. For the restart, prefer `live-handoff` there too, if
panes matter. Otherwise `groundctl stop herdr` then `groundctl start herdr`,
with the stop/start caveats above.

Leave `~/.config/herdr/` alone unless a Quest Log item says otherwise. See Quest
Log #22 for the manifest pinning and override story.

## Git layout and tracking

Remotes (unchanged by this audit):

- `origin` = `Skylled/herdr` (our fork, `isFork: true`, parent `herdrdev/herdr`)
- `upstream` = `herdrdev/herdr` (fetch only, in practice)

Branches on `origin` that matter:

| Branch | Tip | What it is |
|---|---|---|
| `codex/rebase-upstream-2026-09-21` | `76a0da21` | the fork.4 build line (fork.4 is `9136cc19` on it); all of it is in `origin/master` |
| `fork/master` | `5f9d5c71` | pre-rebase line of development (old base), fork.4 on the host |
| `backup/pre-rebase-2026-09-21` | `8d0446a3` | `fork/master` + the Q22 report; pre-rebase snapshot |
| `m1-local-master` | `8d0446a3` | identical to the backup above |
| `backup/mac-mini-2026-09-17` | `a6cde880` | fork.1-era snapshot |
| `fix/*` (four) | — | per-patch branches, all on the old base; patches 1-3 merged, 4 not |
| `master` | `8da755fc` | **the build line since 2026-10-02**; fork PRs target it |
| `build/fork-5-ql-283` | `6e5e31ce` | local only, not pushed: `master` + fork.5 bump (`85912345`, the installed build) + the FORK.md draft |
| `docs/fork-5-ql-283` | — | the same commits plus the install record; the PR branch into `master` |

### Tracking config, as found 2026-09-26 on the VM

- **There is no local `master` and no local `main`** in `/Users/kyle/Repos/herdr`.
  The clone has only `codex/rebase-upstream-2026-09-21`, tracking
  `origin/codex/rebase-upstream-2026-09-21`. So the 2026-09-15 foot-gun (local
  `master` tracking `upstream/master`, where a bare `git push` would aim at
  herdrdev) **does not exist on this VM**. Whether it still exists in the M6
  host's clone is unknown; the old record says it was fixed there on 2026-09-15
  (`branch.master.remote = origin`).
- `origin/HEAD` → `origin/master`. On 2026-09-26 that was the stale mirror, 58
  commits behind the base. Since 2026-10-02 it is the build line, so a fresh
  `git checkout master` now gives what we build. The recommendation below was
  written before that, and its first point is mostly moot.

**Recommendation (not applied):**

1. Make the build branch a stable name. Push the build branch to `origin` as
   `fork/master` (it is currently the old-base line; replacing it is a
   non-fast-forward, so that is Kyle's call), or better, a new name such as
   `fork/main`, and set it as the fork's default branch on GitHub so
   `origin/HEAD` points at what we run.
2. Leave `origin/master` as a plain mirror of upstream, or delete it; never build
   from it.
3. Any local `master`/`main` should track `origin`, never `upstream`; and to make
   an accidental push to upstream impossible rather than unlikely:
   `git remote set-url --push upstream DISABLED`.
4. Push with explicit refspecs (`git push origin HEAD:refs/heads/<name>`).

## Loose ends

- **`q22-manifest-override-report.md` is tracked at the repo root again.** It was
  deliberately untracked on 2026-09-15 (`79dd4b59`: "analysis of our deployment
  … not herdr source. It belongs on Quest Log #22"), then re-added on 2026-09-20
  (`b3228938`, a Sonnet session) and carried through the rebase. It describes the
  old `0.9.0` binary and the old base. Recommend moving it to Quest Log #22 and
  removing it from the tree in its own commit. Not touched here.
- **Patch 4's branch** is on the old base and unmerged; keep as a record or
  delete, but never merge.
- **`fork/master`, `m1-local-master`, both `backup/*`** are old-base snapshots.
  Once the M6 host is confirmed on a post-rebase build, three of the four are
  redundant.
- **The VM build was never given a bump or a digest commit** (see
  [Version label](#version-label)).
- **The agy screen tests are gone** from the build branch; patches 5 and 6 are
  protected by live smoke tests only.
- **#55 fleet acceptance test** (patch 3) and **agy live prompt-box check**
  (patch 6) are still outstanding.
- **Upstream `28360107` (#4457)** needs reading against patches 2 and 3 before
  the next rebase.
- **VM codex override** must be dropped when the build includes #4563.
- **Patches from Skylled/herdr#2** (`139e4d84` agy/opencode, `c4320480` codex
  `live_prompt_box`) are on the build branch but not inventoried above.

## Base decision

**2026-09-15: stay on `58271459`.** Kyle: *"let's stay put. Everything works, so
let's keep it that way."* The reasoning — installing is the expensive operation,
and a rebase would make one restart deliver our patches *and* many unexercised
upstream commits at once — still holds as a principle.

**2026-09-21: rebased onto `5a649142` anyway**, on
`codex/rebase-upstream-2026-09-21`, and that is what the VM has run since
2026-09-24. No record of who decided or why was found in the repo. The VM was a
fresh install, so the "one variable per restart" concern did not apply there; it
still applies to the M6 host if it moves from `0.9.0+fork.4`.

Next time, make the rebase its own job: rebase, full suite, install, verify, record
here, and only then land anything new on top.
