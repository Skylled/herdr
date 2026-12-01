use super::*;

// QL-321 explicitly requests captured Claude screens for this fork. Load both
// shipping manifests directly so user overrides cannot affect the regressions.
fn ql321_claude_manifests() -> Vec<LoadedManifest> {
    [
        include_str!("../manifests/claude.toml"),
        include_str!("../../../distribution/agent-detection/claude.toml"),
    ]
    .into_iter()
    .map(|content| {
        loaded_manifest(
            parse_manifest(content).unwrap(),
            ManifestSource::Bundled,
            None,
            None,
            false,
        )
        .unwrap()
    })
    .collect()
}

fn ql321_claude_explain(loaded: &LoadedManifest, screen: &str, title: &str) -> DetectionExplain {
    evaluate_loaded_manifest(
        Agent::Claude,
        DetectionInput {
            screen,
            osc_title: title,
            osc_progress: "",
        },
        loaded.clone(),
        false,
    )
}

#[test]
fn ql321_claude_dialog_fixtures_name_blockers() {
    let fixtures = [
        (
            include_str!("../fixtures/claude-dialogs/claude-2.1.291-trust-100.txt"),
            "trust_folder_prompt",
        ),
        (
            include_str!("../fixtures/claude-dialogs/claude-2.1.291-trust-60.txt"),
            "trust_folder_prompt",
        ),
        (
            include_str!("../fixtures/claude-dialogs/claude-2.1.291-trust-cursor-yes-100.txt"),
            "trust_folder_prompt",
        ),
        (
            include_str!("../fixtures/claude-dialogs/claude-2.1.291-mcp-100.txt"),
            "mcp_server_prompt",
        ),
        (
            include_str!("../fixtures/claude-dialogs/claude-2.1.291-mcp-60.txt"),
            "mcp_server_prompt",
        ),
        (
            include_str!("../fixtures/claude-dialogs/claude-2.1.291-mcp-cursor-use-100.txt"),
            "mcp_server_prompt",
        ),
        (
            include_str!("../fixtures/claude-dialogs/claude-2.1.291-mcp-two-servers-100.txt"),
            "mcp_servers_select",
        ),
        (
            include_str!("../fixtures/claude-dialogs/claude-2.1.291-perm-write-100.txt"),
            "file_permission_prompt",
        ),
        (
            include_str!("../fixtures/claude-dialogs/claude-2.1.291-perm-edit-100.txt"),
            "file_permission_prompt",
        ),
        (
            include_str!("../fixtures/claude-dialogs/claude-2.1.291-perm-edit-outside-100.txt"),
            "file_permission_prompt",
        ),
        (
            include_str!("../fixtures/claude-dialogs/claude-2.1.291-perm-mkdir-100.txt"),
            "bash_permission_prompt",
        ),
        (
            include_str!("../fixtures/claude-dialogs/claude-2.1.291-perm-npmtest-100.txt"),
            "bash_permission_prompt",
        ),
        (
            include_str!("../fixtures/claude-dialogs/claude-2.1.291-perm-curl-100.txt"),
            "bash_permission_prompt",
        ),
    ];
    let idle = include_str!("../fixtures/claude-dialogs/claude-2.1.291-idle-100.txt");
    for loaded in ql321_claude_manifests() {
        for (fixture, expected) in fixtures {
            // Every selectable line can carry the cursor. Preserve all controls.
            let unselected = fixture.replace('❯', " ");
            let mut screens = vec![fixture.to_string()];
            let region = after_last_horizontal_rule(&unselected);
            for line in region.lines().filter(|line| {
                let line = line.trim();
                line.starts_with("1.")
                    || line.starts_with("2.")
                    || line.starts_with("3.")
                    || line.starts_with("Use ")
                    || line.starts_with("Continue ")
                    || line.starts_with("Yes,")
                    || line.starts_with("No,")
                    || line.starts_with('[')
                    || line == "Enable selected"
            }) {
                screens.push(unselected.replacen(line, &format!("❯ {}", line.trim()), 1));
            }
            for screen in screens {
                for title in ["", "✳ Dialog | fixture"] {
                    let result = ql321_claude_explain(&loaded, &screen, title);
                    assert_eq!(result.state, AgentState::Blocked, "{expected}: {screen}");
                    assert_eq!(
                        result.matched_rule.as_ref().map(|r| r.id.as_str()),
                        Some(expected)
                    );
                    assert!(result.visible_blocker);
                    assert!(!result.visible_working);
                    assert!(!result.skip_state_update);
                }
            }
            // A complete old dialog in transcript must not claim the live prompt.
            let quoted = format!("{fixture}\n{idle}");
            let result = ql321_claude_explain(&loaded, &quoted, "");
            assert_eq!(result.state, AgentState::Idle, "{expected}");
            assert!(!result.visible_blocker);
            // Partial dialogs should not claim a precise rule without controls.
            for footer in [
                "Esc to cancel",
                "Tab to amend",
                "Enter to confirm",
                "Space to select",
                "Esc to reject all",
            ] {
                if expected == "bash_permission_prompt" || !fixture.contains(footer) {
                    continue;
                }
                let result = ql321_claude_explain(&loaded, &fixture.replace(footer, ""), "");
                assert_ne!(
                    result.matched_rule.as_ref().map(|r| r.id.as_str()),
                    Some(expected),
                    "{expected}: missing {footer}"
                );
            }
        }
    }
}

#[test]
fn ql321_claude_mcp_summary_and_dialog_precedence() {
    // QL-390 removes the former shell-only working rule. Retain the existing
    // independent MCP and dialog checks from this legacy fork regression.
    let fixture = include_str!("../fixtures/claude-dialogs/background-shells.txt");
    for loaded in ql321_claude_manifests() {
        let idle = include_str!("../fixtures/claude-dialogs/claude-2.1.291-idle-100.txt");
        let result = ql321_claude_explain(&loaded, idle, "");
        assert_eq!(result.state, AgentState::Idle);
        assert!(!result.visible_working);
        // MCP work retains its existing separate signal.
        let mcp = fixture.replace("1 shell still running", "2 MCP tasks still running");
        let result = ql321_claude_explain(&loaded, &mcp, "");
        assert_eq!(result.state, AgentState::Working);
        assert_eq!(
            result.matched_rule.as_ref().map(|r| r.id.as_str()),
            Some("background_mcp_task_working")
        );
        // Stale activity above a newly drawn dialog must yield to that dialog.
        let dialog = include_str!("../fixtures/claude-dialogs/claude-2.1.291-perm-edit-100.txt");
        let screen = format!("{fixture}\n{dialog}");
        let result = ql321_claude_explain(&loaded, &screen, "");
        assert_eq!(result.state, AgentState::Blocked);
        assert!(!result.visible_working);
    }
}

// Quest Log #239 explicitly requests a screen fixture for this fork regression.
// Exercise both shipping copies with OSC titles: screen text alone misses the bug.
#[test]
fn codex_queued_question_working_fixture() {
    let fixture = include_str!("../fixtures/codex-queued-question-working.txt");
    for content in [
        include_str!("../manifests/codex.toml"),
        include_str!("../../../distribution/agent-detection/codex.toml"),
    ] {
        let loaded = loaded_manifest(
            parse_manifest(content).unwrap(),
            ManifestSource::Bundled,
            None,
            None,
            false,
        )
        .unwrap();
        for screen in [
            fixture.to_string(),
            fixture.replace('\n', "\r\n"),
            fixture.replace("? 1 question", "? 2 questions · 30s"),
            fixture.replace("shift+← to answer", "alt+↑ to answer"),
            fixture.replace("    shift+← to answer\n", ""),
            fixture.replace("Working", "Thinking"),
            fixture.replace(" • esc to interrupt", ""),
        ] {
            for title in [
                "",
                "Queued question | herdr",
                "⠋ Queued question | herdr",
                "[ ! ] Action Required | herdr",
                "[ . ] Action Required | herdr",
            ] {
                let result = evaluate_loaded_manifest(
                    Agent::Codex,
                    DetectionInput {
                        screen: &screen,
                        osc_title: title,
                        osc_progress: "",
                    },
                    loaded.clone(),
                    false,
                );
                assert_eq!(result.state, AgentState::Working, "{screen:?}, {title:?}");
                assert!(result.visible_working);
                assert!(!result.visible_blocker);
            }
        }
        // Without live working evidence, an Action Required title remains blocked.
        // Real modal controls and later response markers must not be overridden.
        for screen in [
            fixture.replace("• Working (1m 13s • esc to interrupt)\n", ""),
            fixture.replace("  ? 1 question\n", ""),
            fixture.replace(
                "Working (1m 13s • esc to interrupt)",
                "Reconnect failed — check the endpoint, then relaunch (1m 13s)",
            ),
            fixture.replace("› Ask Codex", "• Finished\n› Ask Codex"),
            fixture.replace(
                "    shift+← to answer",
                "    press enter to confirm or esc to cancel",
            ),
            fixture.replace("    shift+← to answer", "    enter to submit answer"),
            fixture.replace("    shift+← to answer", "    allow command?"),
            // Approval dialogs drawn under a still-visible status and queue.
            fixture.replace(
                "    shift+← to answer",
                "    shift+← to answer\nWould you like to run the following command?",
            ),
            fixture.replace(
                "    shift+← to answer",
                "    shift+← to answer\nWould you like to make the following edits?",
            ),
            fixture.replace(
                "    shift+← to answer",
                "    shift+← to answer\n  Do you want to approve network access to example.com?",
            ),
            fixture.replace(
                "    shift+← to answer",
                "    shift+← to answer\nProceed? [y/n]",
            ),
            fixture.replace(
                "    shift+← to answer",
                "    shift+← to answer\n  1. Yes, proceed (y)",
            ),
            fixture.replace(
                "    shift+← to answer",
                "    shift+← to answer\nWaiting for permission",
            ),
            fixture.replace(
                "    shift+← to answer",
                "    shift+← to answer\nesc to cancel",
            ),
            fixture.replace(
                "    shift+← to answer",
                "    shift+← to answer\nenter to select",
            ),
        ] {
            let result = evaluate_loaded_manifest(
                Agent::Codex,
                DetectionInput {
                    screen: &screen,
                    osc_title: "[ ! ] Action Required | herdr",
                    osc_progress: "",
                },
                loaded.clone(),
                false,
            );
            assert_eq!(result.state, AgentState::Blocked, "{screen:?}");
            assert!(result.visible_blocker);
            assert!(!result.visible_working);
        }
    }
}

fn codex_manifests() -> Vec<LoadedManifest> {
    [
        include_str!("../manifests/codex.toml"),
        include_str!("../../../distribution/agent-detection/codex.toml"),
    ]
    .into_iter()
    .map(|content| {
        loaded_manifest(
            parse_manifest(content).unwrap(),
            ManifestSource::Bundled,
            None,
            None,
            false,
        )
        .unwrap()
    })
    .collect()
}

// QL-390 explicitly requests bundled/catalog screen regressions for this fork.
// Only the 120-column sample is a capture; other screens are adversarial inputs,
// not claims about how Codex wraps a narrower PTY.
#[test]
fn ql390_codex_background_terminal_idle_and_blockers() {
    let capture = "\
  1 background terminal running · /ps to view · /stop to close

                                    ⚠ 5h limit: 14% left · resets at 6:10 PM · /status

› Ask Codex to do anything

  GPT-6.1-Sol medium · ~/Repos/herdr/.worktrees/ql-390-herdr-handoff-redraw-agy-7dc87103 · Read fleet and quest guidanc…
  ? for shortcuts                                                                             ⚠ 2 warnings · f2 to view
";
    let composer = "› Ask Codex to do anything\n\n  GPT-6.1-Sol medium · ~/Repos/herdr\n";
    for loaded in codex_manifests() {
        let evaluate = |screen: &str, title: &str| {
            evaluate_loaded_manifest(
                Agent::Codex,
                DetectionInput {
                    screen,
                    osc_title: title,
                    osc_progress: "",
                },
                loaded.clone(),
                false,
            )
        };
        let mut idle = vec![
            capture.to_string(),
            capture.replace('\n', "\r\n"),
            capture.replace("1 background terminal", "2 background terminals"),
            capture.replace("1 background terminal", "12 background terminals"),
            composer.to_string(),
            format!("{composer}  ? for shortcuts\n"),
            format!("{composer}\t? for shortcuts\t⚠\t10\twarnings\t·\tf2 to view\t\n"),
            format!("  Worked for 7m 52s • 2:10 PM\n{composer}"),
        ];
        for warnings in ["1 warning", "2 warnings", "10 warnings", "123 warnings"] {
            idle.push(capture.replace("2 warnings", warnings));
        }
        // These strings in a prior response are not live menu controls.
        for history in [
            "• The previous input had [Pasted text #1: 12 lines]",
            "• The instructions mention enter select and esc close.",
        ] {
            idle.push(format!("{history}\n{capture}"));
        }
        for screen in idle {
            for title in ["", "Codex | herdr"] {
                let result = evaluate(&screen, title);
                assert_eq!(result.state, AgentState::Idle, "{screen:?}");
                assert!(result.visible_idle, "{screen:?}");
                assert!(
                    !result.visible_working && !result.visible_blocker,
                    "{screen:?}"
                );
                assert!(result.fallback_reason.is_none(), "{screen:?}");
            }
        }

        // Reject one extra line as well as multiple lines, at every indentation.
        // Assert the state, so neither fallback Idle nor OSC idle masks a rejection.
        let mut unsupported = vec![
            composer.replace(" · ~/Repos/herdr", " ·"),
            composer.replace(" · ~/Repos/herdr", " ·   "),
            format!("{composer}  extra output line 1\n  extra output line 2\n"),
            format!("{composer}  Compiling herdr v0.1.0\n  Finished dev\n  Running unittests\n"),
            "› Ask Codex to do anything\n  [Pasted text #1: 12 lines]\n  model · /work\n"
                .to_string(),
            // Unsupported wrapping must fail closed, never be called a capture.
            format!("{composer}  wrapped/path\n  ? for shortcuts\n"),
            "› Ask Codex to do anything\n  model\n  · /work\n".to_string(),
            format!("{composer}  ? for shortcuts\n  ⚠ 2 warnings · f2 to view\n"),
        ];
        for indent in ["  ", "   ", "    ", "\t\t"] {
            for extra in [
                "extra output line 1",
                "Compiling herdr v0.1.0",
                "[1] Option",
                "? Select an option",
                "↑↓ navigate",
                "1. Yes   2. No",
                "❯ 1. Yes",
                "[Pasted text #1: 12 lines]",
            ] {
                unsupported.push(format!("{composer}{indent}{extra}\n"));
            }
        }
        for tail in [
            " arbitrary output",
            " ·",
            " ⚠ warnings · f2 to view",
            " ⚠ 1 warning",
            " ⚠ 2 warnings · f2 to view arbitrary output",
            " ⚠ 2 warnings · f3 to view",
            " · enter select",
            " ⚠ -1 warnings · f2 to view",
        ] {
            unsupported.push(format!("{composer}  ? for shortcuts{tail}\n"));
        }
        for screen in unsupported {
            for title in ["", "Codex | herdr"] {
                let result = evaluate(&screen, title);
                assert_eq!(result.state, AgentState::Unknown, "{screen:?}");
                assert!(!result.visible_idle, "{screen:?}");
            }
        }

        for activity in [
            "• Working (12s • esc to interrupt)",
            "Thinking (45s • esc to interrupt)",
            "Working (12s)",
            "• Queued follow-up inputs",
        ] {
            let screen = format!("{activity}\n{capture}");
            let result = evaluate(&screen, "");
            assert_eq!(result.state, AgentState::Working, "{screen:?}");
            assert!(result.visible_working && !result.visible_idle, "{screen:?}");
        }

        // Menu-shaped prose above the live composer/activity is history, even
        // when it occupies full lines rather than appearing mid-sentence.
        for history in [
            "• Choose an answer:\n  1. Yes — push the branch\n  2. No — keep it local\n",
            "• The old key hint was:\n  enter select · esc close\n",
            "• The old update hint was:\n  enter continue · esc skip\n",
        ] {
            for activity in ["", "• Working (12s • esc to interrupt)\n"] {
                let screen = format!("{history}{activity}{capture}");
                for title in ["", "Codex | herdr"] {
                    let result = evaluate(&screen, title);
                    let working = !activity.is_empty();
                    assert_eq!(
                        result.state,
                        if working {
                            AgentState::Working
                        } else {
                            AgentState::Idle
                        },
                        "{screen:?}"
                    );
                    assert!(!result.visible_blocker, "{screen:?}");
                    assert_eq!(result.visible_idle, !working, "{screen:?}");
                    assert_eq!(result.visible_working, working, "{screen:?}");
                }
            }
        }

        // Only the bottom review picker was captured live. These permission
        // and update screens are regression inputs below the composer, not
        // evidence for dialogs above a retained composer.
        let exec_options = "  1. Yes, proceed (y)\n  2. Yes, and don't ask again for commands that start with `git status` (a)\n  3. No, and tell Codex what to do differently (esc)\n";
        for dialog in [
            "Would you like to run the following command?\n$ git status\n  › 1. Yes, proceed (y)\n    2. Yes, and don't ask again for commands that start with `git status` (a)\n    3. No, and tell Codex what to do differently (esc)\n\nPress enter to confirm or esc to cancel\n",
            "Would you\nlike to run this command?\n$ git status\n",
            "Do you trust the contents\nof this directory?\n",
            "Waiting for\npermission\n",
            "Press enter to\nconfirm or esc to cancel\n",
            "esc\ndismiss\n",
            "q to\nquit\n",
            // Synthetic two-option alternatives; exec approval has three.
            "  › 1. Yes\n    2. No\n",
            "  ❯ 1. Yes\n    2. No\n",
            "Select a review preset\n\n› 1. Review against a base branch  (PR Style)\n  2. Review uncommitted changes\n  3. Review a commit\n  4. Custom review instructions\n\n  enter select · esc back\n",
            "    1. Yes\n    2. No\n",
            "  1. Yes\n› 2. No\n",
            "  1. Yes\n  ❯ 2. No\n",
            "Choose a task\n  › 1. first task\n    2. second task\n  ↑↓ navigate · enter select · esc close\n",
            "Choose a task\n  navigate · enter select · esc close\n",
            "Update available · 0.157.0 → 0.158.0\n  › 1. Update now\n    2. Skip\n    3. Skip until next version\n  enter continue · esc skip\n",
            exec_options,
        ] {
            let screen = format!("{composer}{dialog}");
            for title in ["", "Codex | herdr"] {
                let result = evaluate(&screen, title);
                assert_eq!(result.state, AgentState::Blocked, "{screen:?}");
                assert!(result.visible_blocker && !result.visible_idle, "{screen:?}");
            }
        }
        // Defensive, unverified above-composer layouts are Unknown, never an
        // actionable Idle or a false Blocker. Approval wording is conservative
        // even in quoted history; ordinary prose lists above remain Idle.
        for menu in [
            "  › 1. Yes\n    2. No\n",
            "  1. Yes\n  ❯ 2. No\n",
            "  › 1. Yes, proceed (y)\n  2. Yes, and don't ask again for commands that start with `git status` (a)\n  3. No, and tell Codex what to do differently (esc)\n",
            exec_options,
            "  1. Yes,\n     proceed (y)\n  2. No\n",
        ] {
            for screen in [format!("{menu}\n{capture}"), format!("{menu}\n{capture}").replace('\n', "\r\n")] {
                for title in ["", "Codex | herdr"] {
                    let result = evaluate(&screen, title);
                    assert_eq!(result.state, AgentState::Unknown, "{screen:?}");
                    assert!(!result.visible_idle && !result.visible_blocker, "{screen:?}");
                    assert!(!result.visible_working, "{screen:?}");
                }
            }
        }
        // The same approval history must not override a genuine working turn.
        let screen = format!("{exec_options}• Working (12s • esc to interrupt)\n{capture}");
        let result = evaluate(&screen, "");
        assert_eq!(result.state, AgentState::Working);
        assert!(result.visible_working && !result.visible_blocker);

        // The bottom menu guard must handle all three exec selections even
        // without a question/header or the existing confirmation-footer rule.
        for selected in [1, 2, 3] {
            let options =
                exec_options.replace(&format!("  {selected}."), &format!("› {selected}."));
            for screen in [
                options.clone(),
                format!("{options}\n  "),
                options.replace('\n', "\r\n"),
            ] {
                for title in ["", "Codex | herdr"] {
                    let result = evaluate(&screen, title);
                    assert_eq!(result.state, AgentState::Blocked, "{screen:?}");
                    assert!(result.visible_blocker && !result.visible_idle, "{screen:?}");
                }
            }
        }
        let result = evaluate("  › 1. Yes\n    2. No\n", "Codex | herdr");
        assert_eq!(result.state, AgentState::Blocked);
        assert!(result.visible_blocker);

        // Earshot refuses this named fallback; don't silently replace the global
        // known-agent policy just to make a negative screen test pass.
        let fallback = evaluate("an unrecognized screen", "");
        assert_eq!(fallback.state, AgentState::Idle);
        assert!(!fallback.visible_idle);
        assert_eq!(
            fallback.fallback_reason.as_deref(),
            Some("default_known_agent_idle_fallback")
        );
    }
}

// Quest Log QL-283 explicitly requests agy screen fixtures for this fork
// regression: agy 1.2.14 draws a footer under its prompt box, which the
// anchored idle rule did not allow. Captures are real; account emails are
// replaced with user@example.com.
fn agy_manifests() -> Vec<LoadedManifest> {
    [
        include_str!("../manifests/antigravity.toml"),
        include_str!("../../../distribution/agent-detection/antigravity.toml"),
    ]
    .into_iter()
    .map(|content| {
        loaded_manifest(
            parse_manifest(content).unwrap(),
            ManifestSource::Bundled,
            None,
            None,
            false,
        )
        .unwrap()
    })
    .collect()
}

fn explain_agy(loaded: &LoadedManifest, screen: &str) -> DetectionExplain {
    evaluate_loaded_manifest(
        Agent::Antigravity,
        DetectionInput {
            screen,
            osc_title: "",
            osc_progress: "",
        },
        loaded.clone(),
        false,
    )
}

const AGY_1_2_14_IDLE: &str = include_str!("../fixtures/agy-1.2.14-idle.txt");
const AGY_1_2_14_FOOTER: &str =
    "? for shortcuts                                                       Gemini 3.8 Flash · high";

// QL-22's caveat: a looser idle rule must never call an approval dialog idle.
// The permission capture is from 2026-09-12 (agy 1.2.5 wording, see the Q22
// report); the trust dialog is a 1.2.14 capture. The changelog shipped inside
// agy 1.2.14 says approval prompts now name the action, "for example `Run this
// command?`, `Allow access to this URL?`, or `Allow calling this tool?`", so
// those titles are vetoed too, including when drawn above a live prompt box.
#[test]
fn agy_approval_dialogs_are_never_idle() {
    let permission = include_str!("../fixtures/agy-permission-run-command.txt");
    let trust = include_str!("../fixtures/agy-1.2.14-trust-dialog.txt");
    let box_and_footer = AGY_1_2_14_IDLE
        .split_once("\n\n─")
        .map(|(_, rest)| format!("─{rest}"))
        .unwrap();
    let dialogs = [
        "Allow access to this URL?\n> 1. Yes, allow access\n  2. No, deny access\n\n  ↑/↓ Navigate · enter Confirm\n",
        "Allow calling this tool?\n> 1. Yes, allow tool call\n  2. No, cancel\n",
        "Approve this action?\n> 1. Yes, allow tool call\n  2. No, cancel\n",
        "Send input to this task?\n> 1. Yes, send input\n  2. No, cancel\n",
        "Do you want to proceed?\n> 1. Yes, accept this change\n  2. No, cancel\n",
        "Run this command?\n> 1. Yes, run command\n  2. No, cancel\n",
        "  ↑/↓ Navigate · enter Confirm\n",
    ];
    for loaded in agy_manifests() {
        for screen in [
            permission.to_string(),
            permission.replace('\n', "\r\n"),
            format!("{permission}\n{box_and_footer}"),
            trust.to_string(),
            trust.replace('\n', "\r\n"),
            format!("{trust}\n{box_and_footer}"),
        ] {
            let result = explain_agy(&loaded, &screen);
            assert_eq!(result.state, AgentState::Blocked, "{screen:?}");
            assert!(result.visible_blocker, "{screen:?}");
            assert!(!result.visible_idle, "{screen:?}");
        }
        for dialog in dialogs {
            for screen in [
                AGY_1_2_14_IDLE.replace("\n\n─", &format!("\n\n{dialog}\n─")),
                AGY_1_2_14_IDLE.replace(
                    "\n\n─",
                    &format!("\n\n{dialog}{}\n─", "output\n".repeat(20)),
                ),
                format!("{dialog}\n{box_and_footer}"),
            ] {
                let result = explain_agy(&loaded, &screen);
                assert!(!result.visible_idle, "{screen:?}");
                assert_ne!(
                    result.matched_rule.map(|rule| rule.state),
                    Some(AgentState::Idle),
                    "{screen:?}"
                );
            }
        }
    }
}

#[test]
fn agy_prompt_box_is_idle_with_and_without_the_1_2_14_footer() {
    let older = include_str!("../fixtures/agy-1.2.1-idle.txt");
    for loaded in agy_manifests() {
        for screen in [
            AGY_1_2_14_IDLE.to_string(),
            AGY_1_2_14_IDLE.replace('\n', "\r\n"),
            format!("{AGY_1_2_14_IDLE}\n\n"),
            format!("  40. Forty is the last number.\n\n{AGY_1_2_14_IDLE}"),
            AGY_1_2_14_IDLE.replace("Gemini 3.8 Flash · high", "Gemini 3.5 Pro · low"),
            AGY_1_2_14_IDLE.replace(AGY_1_2_14_FOOTER, "? for shortcuts"),
            AGY_1_2_14_IDLE.replace(AGY_1_2_14_FOOTER, "  ? for shortcuts  "),
            older.to_string(),
            older.replace('\n', "\r\n"),
        ] {
            let result = explain_agy(&loaded, &screen);
            assert_eq!(result.state, AgentState::Idle, "{screen:?}");
            assert!(result.visible_idle, "{screen:?}");
            assert!(result.fallback_reason.is_none(), "{screen:?}");
        }
        // Anything the rule cannot vouch for falls back rather than reading idle.
        for screen in [
            AGY_1_2_14_IDLE.replace("\n>\n", "\n> half a thought\n"),
            AGY_1_2_14_IDLE.replace(AGY_1_2_14_FOOTER, "Gemini 3.8 Flash · high"),
            AGY_1_2_14_IDLE.replace(AGY_1_2_14_FOOTER, "x ? for shortcuts"),
            format!("{AGY_1_2_14_IDLE}later output"),
            format!("{AGY_1_2_14_IDLE}{AGY_1_2_14_FOOTER}"),
            AGY_1_2_14_IDLE.replace('─', "═"),
            AGY_1_2_14_IDLE.replace("\n>\n", "\n❯\n"),
        ] {
            let result = explain_agy(&loaded, &screen);
            assert!(!result.visible_idle, "{screen:?}");
            assert!(result.matched_rule.is_none(), "{screen:?}");
        }
    }
}

// The working capture is agy 1.2.1 from Earshot's prompt-signature fixtures
// (2026-09-11). agy keeps drawing the prompt box mid-turn, so the 1.2.14
// variants put the same spinner above the box and footer.
#[test]
fn agy_turn_in_progress_is_working_not_idle() {
    let older = include_str!("../fixtures/agy-1.2.1-working.txt");
    for loaded in agy_manifests() {
        for screen in [
            older.to_string(),
            older.replace('\n', "\r\n"),
            AGY_1_2_14_IDLE.replace("\n\n─", "\n\n⣻  Generating...\n─"),
            AGY_1_2_14_IDLE.replace(
                "\n\n─",
                &format!("\n\n⠋  Thinking...\n{}─", "output\n".repeat(20)),
            ),
        ] {
            let result = explain_agy(&loaded, &screen);
            assert_eq!(result.state, AgentState::Working, "{screen:?}");
            assert!(result.visible_working, "{screen:?}");
            assert!(!result.visible_idle, "{screen:?}");
        }
        for footer in [
            "esc to cancel",
            "esc to interrupt",
            "? for shortcuts · esc to interrupt",
        ] {
            let screen = AGY_1_2_14_IDLE.replace(AGY_1_2_14_FOOTER, footer);
            assert!(!explain_agy(&loaded, &screen).visible_idle, "{screen:?}");
        }
    }
}

// QL-378 explicitly requests captured-screen regression tests in this fork.
// See fixtures/agy-1.3.3/README.md for capture provenance and probe limits.
const AGY_1_3_3_IDLE: &str = include_str!("../fixtures/agy-1.3.3/idle-100.txt");
const AGY_1_3_3_WORKING: &str = include_str!("../fixtures/agy-1.3.3/working-100.txt");
const AGY_1_3_3_APPROVAL: &str = include_str!("../fixtures/agy-1.3.3/approval-100.txt");

#[test]
fn agy_1_3_3_captured_states_and_idle_vetoes() {
    let after_turn = include_str!("../fixtures/agy-1.3.3/idle-after-turn-100.txt");
    let live_working = include_str!("../fixtures/agy-1.3.3/live-working-61.txt");
    let trust = include_str!("../fixtures/agy-1.3.3/trust-100.txt");
    let help = include_str!("../fixtures/agy-1.3.3/help-menu-100.txt");
    for loaded in agy_manifests() {
        for (capture, expected) in [
            (AGY_1_3_3_IDLE, AgentState::Idle),
            (after_turn, AgentState::Idle),
            (AGY_1_3_3_WORKING, AgentState::Working),
            (live_working, AgentState::Working),
            (AGY_1_3_3_APPROVAL, AgentState::Blocked),
            (trust, AgentState::Blocked),
        ] {
            for screen in [capture.to_string(), capture.replace('\n', "\r\n")] {
                let result = explain_agy(&loaded, &screen);
                assert_eq!(result.state, expected, "{screen:?}");
                assert!(result.fallback_reason.is_none(), "{screen:?}");
                assert_eq!(result.visible_idle, expected == AgentState::Idle);
                assert_eq!(result.visible_working, expected == AgentState::Working);
                assert_eq!(result.visible_blocker, expected == AgentState::Blocked);
            }
        }
        assert!(!explain_agy(&loaded, help).visible_idle);

        // Derived probes, not additional real captures: a notice above the box
        // cannot hide active controls or create a prompt in an arbitrary screen.
        let notice = "Verbosity now defaults to medium\n";
        for (screen, expected) in [
            (format!("{notice}{AGY_1_3_3_IDLE}"), AgentState::Idle),
            (format!("{notice}{AGY_1_3_3_WORKING}"), AgentState::Working),
            (format!("{notice}{AGY_1_3_3_APPROVAL}"), AgentState::Blocked),
            // Between redraws the interrupt footer alone still means working.
            (
                AGY_1_3_3_WORKING
                    .lines()
                    .filter(|line| !line.contains("Running command..."))
                    .collect::<Vec<_>>()
                    .join("\n"),
                AgentState::Working,
            ),
            // Modern permission controls survive title/body truncation.
            (
                AGY_1_3_3_APPROVAL
                    .lines()
                    .rev()
                    .take(2)
                    .collect::<Vec<_>>()
                    .into_iter()
                    .rev()
                    .collect::<Vec<_>>()
                    .join("\n"),
                AgentState::Blocked,
            ),
        ] {
            let result = explain_agy(&loaded, &screen);
            assert_eq!(result.state, expected, "{screen:?}");
            assert_eq!(result.visible_idle, expected == AgentState::Idle);
            assert!(result.fallback_reason.is_none(), "{screen:?}");
        }
        // Only the observed permissions warning is an alternate footer.
        // These warning variants are derived from the live 61-column capture.
        for warning in [
            "Global config.json no...              Gemini 3.8 Flash · high",
            "Global config.json not found. Using cached permissions.",
        ] {
            let screen = AGY_1_3_3_IDLE
                .lines()
                .map(|line| {
                    if line.starts_with("? for shortcuts") {
                        warning
                    } else {
                        line
                    }
                })
                .collect::<Vec<_>>()
                .join("\n");
            let result = explain_agy(&loaded, &screen);
            assert!(result.visible_idle, "{screen:?}");
            assert!(result.fallback_reason.is_none());
            let busy = format!("⠋  Running command...\n{screen}");
            assert!(!explain_agy(&loaded, &busy).visible_idle);
        }
        for screen in [
            notice.to_string(),
            format!("{AGY_1_3_3_IDLE}unrecognised footer\n"),
            AGY_1_3_3_IDLE.replace("\n>\n", "\n> typed draft\n"),
            // A spinner may show a thought summary, not just an -ing verb.
            format!("⠋  Reviewing the result\n{AGY_1_3_3_IDLE}"),
            format!("↑/↓ Navigate · tab Amend\nesc to cancel\n{AGY_1_3_3_IDLE}"),
            format!("↑/↓ Navigate · enter Select · esc Skip\n{AGY_1_3_3_IDLE}"),
        ] {
            assert!(!explain_agy(&loaded, &screen).visible_idle, "{screen:?}");
        }
    }
}

// QL-390 explicitly requests real narrow/wide screen regressions in this fork.
#[test]
fn agy_1_3_5_mode_prompts_survive_narrow_clients() {
    let captures = [
        include_str!("../fixtures/agy-1.3.5/idle-mode0-60.txt"),
        include_str!("../fixtures/agy-1.3.5/idle-mode1-60.txt"),
        include_str!("../fixtures/agy-1.3.5/idle-mode2-60.txt"),
        include_str!("../fixtures/agy-1.3.5/idle-mode3-60.txt"),
        include_str!("../fixtures/agy-1.3.5/idle-mode0-100.txt"),
        include_str!("../fixtures/agy-1.3.5/idle-mode1-100.txt"),
        include_str!("../fixtures/agy-1.3.5/idle-mode2-100.txt"),
        include_str!("../fixtures/agy-1.3.5/idle-mode3-100.txt"),
    ];
    for loaded in agy_manifests() {
        for capture in captures {
            for screen in [capture.to_string(), capture.replace('\n', "\r\n")] {
                let result = explain_agy(&loaded, &screen);
                assert_eq!(result.state, AgentState::Idle, "{screen:?}");
                assert!(result.visible_idle, "{screen:?}");
                assert!(result.fallback_reason.is_none());
            }
            for screen in [
                format!("⠋  Thinking...\n{capture}"),
                capture.replace("? for shortcuts", "esc to cancel"),
                capture.replace("? for shortcuts", "· 1 task"),
                format!("{capture}typed below the composer"),
            ] {
                assert!(!explain_agy(&loaded, &screen).visible_idle, "{screen:?}");
            }
        }
        let default = captures[2];
        for draft in [
            "some typed input",
            "Auto pilot",
            "Plan something",
            "Accept-edits draft",
        ] {
            assert!(
                !explain_agy(
                    &loaded,
                    &default.replace("\n>\n", &format!("\n> {draft}\n"))
                )
                .visible_idle
            );
        }
    }
}

#[test]
fn agy_1_3_5_file_and_command_approvals_are_blocked() {
    let file = include_str!("../fixtures/agy-1.3.5/file-access-60.txt");
    let wide_file = include_str!("../fixtures/agy-1.3.5/file-access-100.txt");
    let command = include_str!("../fixtures/agy-1.3.5/command-100.txt");
    let narrow_command = include_str!("../fixtures/agy-1.3.5/command-60.txt");
    // Derived variant for the two-option dialog reported in QL-390.
    let two_options = file
        .replace("  2. Yes, and always allow non-workspace access\n", "")
        .replace("3. No, deny access", "2. No, deny access");
    for loaded in agy_manifests() {
        for capture in [
            file,
            wide_file,
            command,
            narrow_command,
            two_options.as_str(),
        ] {
            for screen in [capture.to_string(), capture.replace('\n', "\r\n")] {
                let result = explain_agy(&loaded, &screen);
                assert_eq!(result.state, AgentState::Blocked, "{screen:?}");
                assert!(result.visible_blocker);
                assert!(!result.visible_idle);
                assert!(!result.visible_working);
                assert!(result.fallback_reason.is_none());
            }
        }
        // Highlight can move to any option without losing blocked detection.
        let deny_selected = file.replace("> 1.", "  1.").replace("  3.", "> 3.");
        assert!(explain_agy(&loaded, &deny_selected).visible_blocker);
        for screen in [
            file.replace("Allow access to this file?", "Read finished"),
            file.replace("Yes, allow access", "Earlier approval"),
            file.replace("No, deny access", "Earlier denial"),
            file.replace("esc to cancel", "? for shortcuts"),
            "Allow access to this file? Yes, allow access. No, deny access. esc to cancel"
                .to_string(),
        ] {
            assert!(!explain_agy(&loaded, &screen).visible_blocker, "{screen:?}");
        }
        // An ordinary working cancel footer must not become blocked.
        let result = explain_agy(&loaded, "Processing file access...\nesc to cancel");
        assert_eq!(result.state, AgentState::Working);
        assert!(result.visible_working);
        assert!(!result.visible_blocker);
    }
}

#[test]
fn agy_bundled_and_published_fix_supersedes_the_idleless_remote_cache() {
    let bundled = include_str!("../manifests/antigravity.toml");
    let published = include_str!("../../../distribution/agent-detection/antigravity.toml");
    assert_eq!(bundled, published);
    let manifest = parse_manifest(bundled).unwrap();
    assert!(manifest.version.unwrap() > ManifestVersion::parse("2026.10.05.1").unwrap());
}

// Codex is only a registry key here; behavior tests supply synthetic rules.
fn remote_manifest(version: &str, state: &str, contains: &str) -> String {
    format!(
        r#"
id = "codex"
version = "{version}"
min_engine_version = 1
updated_at = "2026-06-10T12:00:00Z"

[[rules]]
id = "test"
state = "{state}"
contains = ["{contains}"]
"#
    )
}

fn local_manifest(state: &str, contains: &str) -> String {
    format!(
        r#"
id = "codex"

[[rules]]
id = "test"
state = "{state}"
contains = ["{contains}"]
"#
    )
}

fn rules_manifest(rules: &str) -> String {
    format!(
        r#"
id = "codex"

{rules}
"#
    )
}

fn with_manifest_dirs<T>(name: &str, f: impl FnOnce() -> T) -> T {
    let _guard = crate::config::test_config_env_lock().lock().unwrap();
    let old_config = std::env::var_os("XDG_CONFIG_HOME");
    let old_state = std::env::var_os("XDG_STATE_HOME");
    let base = std::env::temp_dir().join(format!(
        "herdr-manifest-loader-{name}-{}",
        std::process::id()
    ));
    let config_dir = base.join("config");
    let state_dir = base.join("state");
    let _ = std::fs::remove_dir_all(&base);
    std::env::set_var("XDG_CONFIG_HOME", &config_dir);
    std::env::set_var("XDG_STATE_HOME", &state_dir);
    reload_manifests();
    let result = f();
    match old_config {
        Some(value) => std::env::set_var("XDG_CONFIG_HOME", value),
        None => std::env::remove_var("XDG_CONFIG_HOME"),
    }
    match old_state {
        Some(value) => std::env::set_var("XDG_STATE_HOME", value),
        None => std::env::remove_var("XDG_STATE_HOME"),
    }
    reload_manifests();
    let _ = std::fs::remove_dir_all(&base);
    result
}

fn write_remote_codex(content: &str) {
    let path = crate::detect::manifest_update::remote_manifest_path(Agent::Codex);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
    reload_manifests();
}

fn write_remote_codex_without_reload(content: &str) {
    let path = crate::detect::manifest_update::remote_manifest_path(Agent::Codex);
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
}

fn write_local_codex(content: &str) {
    let path = override_path(Agent::Codex).unwrap();
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, content).unwrap();
    reload_manifests();
}

#[test]
fn known_agent_no_match_defaults_to_idle_fallback() {
    with_manifest_dirs("no-match", || {
        write_local_codex(&local_manifest("working", "active-marker"));
        let explain = explain(Agent::Codex, "unmatched-marker");

        assert_eq!(explain.state, AgentState::Idle);
        assert!(!explain.visible_idle);
        assert_eq!(
            explain.fallback_reason.as_deref(),
            Some(DEFAULT_KNOWN_AGENT_IDLE_FALLBACK)
        );
    });
}

#[test]
fn rule_semantics_apply_gates_priority_and_line_regex() {
    with_manifest_dirs("rule-semantics", || {
        write_local_codex(&rules_manifest(
            r#"
[[rules]]
id = "low_contains"
state = "idle"
priority = 1
contains = ["match"]

[[rules]]
id = "high_nested_gates"
state = "working"
priority = 10
contains = ["match"]
all = [
  { any = [{ regex = ["w[io]n"] }, { contains = ["fallback"] }] },
]
not = [
  { contains = ["blocked"] },
]

[[rules]]
id = "line_regex"
state = "blocked"
priority = 20
line_regex = ["^exact line$"]
"#,
        ));

        let high = explain(Agent::Codex, "match win");
        assert_eq!(high.state, AgentState::Working);
        assert_eq!(
            high.matched_rule.as_ref().map(|rule| rule.id.as_str()),
            Some("high_nested_gates")
        );

        let not_gate = explain(Agent::Codex, "match win blocked");
        assert_eq!(not_gate.state, AgentState::Idle);
        assert_eq!(
            not_gate.matched_rule.as_ref().map(|rule| rule.id.as_str()),
            Some("low_contains")
        );

        let line = explain(Agent::Codex, "before\nexact line\nafter");
        assert_eq!(line.state, AgentState::Blocked);
        assert_eq!(
            line.matched_rule.as_ref().map(|rule| rule.id.as_str()),
            Some("line_regex")
        );
    });
}

// A synthetic terminal protocol: live controls may precede a named divider
// and an optional panel, but a newer prompt/output makes them historical.
#[test]
fn end_anchored_footer_gates_allow_only_auxiliary_tail() {
    with_manifest_dirs("footer-tail", || {
        write_local_codex(&rules_manifest(
            r#"
[[rules]]
id = "live_controls"
state = "blocked"
region = "whole_recent"
regex = ['(?i)(?:^|\n)controls:\s+(?:confirm-marker|select-marker\s+navigate-marker)\s+cancel-marker[ \t]*\n---[^\n]*(?:\npanel: \d+(?:\nrow: [^\n]+)+(?:\n… \+\d+ pending)?)?(?:\n[ \t]*)*\z']
"#,
        ));
        let footer = "controls: select-marker navigate-marker cancel-marker";
        for tail in [
            "--- name",
            "--- name\npanel: 5\nrow: active\nrow: pending\nrow: pending\nrow: pending\nrow: done\n",
            "--- name\npanel: 5\nrow: active\nrow: done\n… +3 pending",
        ] {
            let live = format!("old output\n{footer}\n{tail}");
            assert_eq!(explain(Agent::Codex, &live).state, AgentState::Blocked);
            for later in [
                "new output",
                "prompt:",
                "--- next\nprompt:",
                "prompt: continue…",
                "working: processing…",
                "…ordinary output",
                "finished…",
                "… +2 arbitrary words",
            ] {
                assert_eq!(
                    explain(Agent::Codex, &format!("{live}\n{later}")).state,
                    AgentState::Idle
                );
            }
        }
        for tail in [
            "--- name\n… +2 pending",
            "--- name\nrow: active",
            "--- name\npanel: 5",
            "--- name\npanel: 5\nrow: active\n  working: processing…",
            "--- name\npanel: 5\nrow: active\n  prompt: continue…",
        ] {
            assert_eq!(
                explain(Agent::Codex, &format!("{footer}\n{tail}")).state,
                AgentState::Idle
            );
        }
        for controls in [
            "controls: confirm-marker cancel-marker",
            "controls: select-marker\nnavigate-marker cancel-marker",
            "controls:\nselect-marker\nnavigate-marker\ncancel-marker",
        ] {
            assert_eq!(
                explain(Agent::Codex, &format!("{controls}\n--- name")).state,
                AgentState::Blocked
            );
        }
        for controls in [
            "controls: select-marker cancel-marker",
            "controls: navigate-marker cancel-marker",
            "controls: confirm-marker",
            "controls: select-marker unrelated navigate-marker cancel-marker",
            "controls: select-marker\nprompt: navigate-marker cancel-marker",
        ] {
            assert_eq!(
                explain(
                    Agent::Codex,
                    &format!("confirm-marker navigate-marker\n{controls}\n--- name")
                )
                .state,
                AgentState::Idle
            );
        }
    });
}

#[test]
fn paired_alternatives_require_complete_gates_at_bottom_buffer() {
    with_manifest_dirs("paired-alternatives", || {
        write_local_codex(&rules_manifest(
            r#"
[[rules]]
id = "paired"
state = "blocked"
region = "bottom_non_empty_lines(3)"
visible_blocker = true
any = [
  { all = [
    { contains = ["alpha heading"] },
    { regex = ['alpha\s+control\s*\z'] },
  ] },
  { all = [
    { contains = ["beta heading"] },
    { regex = ['beta\s+control\s*\z'] },
  ] },
]
"#,
        ));
        for text in [
            "alpha heading\nalpha control",
            "beta heading\nbeta\ncontrol",
        ] {
            let result = explain(Agent::Codex, text);
            assert_eq!(result.state, AgentState::Blocked);
            assert!(result.visible_blocker);
        }
        for text in [
            "alpha heading\nbeta control",
            "beta heading\nalpha control",
            "beta control",
            "beta heading",
            "beta heading\nbeta control\nnewer content",
            "beta heading\nfiller one\nfiller two\nbeta control",
        ] {
            let result = explain(Agent::Codex, text);
            assert!(result.matched_rule.is_none(), "{text}");
            assert!(!result.visible_blocker, "{text}");
        }
    });
}

#[test]
fn blocked_rule_requires_outer_gate_and_complete_regex_alternative() {
    // Permission-style gates: test engine composition with synthetic controls,
    // not the wording or layout of any bundled agent's dialog.
    with_manifest_dirs("blocked-regex-alternative", || {
        write_local_codex(&rules_manifest(
            r#"
[[rules]]
id = "confirmation"
state = "blocked"
visible_blocker = true
contains = ["authorization-marker"]
any = [
  { contains = ["confirm-marker"] },
  { contains = ["amend-marker"], regex = ['(?i)\brevise\b[^\n]{0,4}\boperation\b'] },
]
"#,
        ));

        for (screen, blocked) in [
            ("authorization-marker confirm-marker", true),
            ("authorization-marker amend-marker revise operation", true),
            ("authorization-marker amend-marker REVISE/OPERATION", true),
            (
                "authorization-marker amend-marker revise----operation",
                true,
            ),
            (
                "authorization-marker amend-marker revise-----operation",
                false,
            ),
            ("authorization-marker amend-marker revise\noperation", false),
            ("authorization-marker amend-marker revised operation", false),
            ("authorization-marker amend-marker revise operations", false),
            ("authorization-marker revise operation", false),
            ("authorization-marker amend-marker", false),
            ("confirm-marker amend-marker revise operation", false),
            ("ordinary output", false),
        ] {
            let result = explain(Agent::Codex, screen);
            assert_eq!(
                result.state,
                if blocked {
                    AgentState::Blocked
                } else {
                    AgentState::Idle
                },
                "{screen:?}"
            );
            assert_eq!(result.visible_blocker, blocked, "{screen:?}");
            assert!(
                !result.visible_idle,
                "fallback idle is not visible idle: {screen:?}"
            );
            assert_eq!(result.matched_rule.is_some(), blocked, "{screen:?}");
        }
    });
}

#[test]
fn blocked_rule_requires_choice_in_region_and_preserves_other_rules() {
    // Trust-style gates: a question needs an option in the same bounded region.
    // A higher-priority rule that fails its gates must not hide another blocker.
    with_manifest_dirs("blocked-choice-region", || {
        write_local_codex(&rules_manifest(
            r#"
[[rules]]
id = "question"
state = "blocked"
priority = 30
region = "bottom_non_empty_lines(3)"
visible_blocker = true
contains = ["question-marker"]
any = [
  { contains = ["accept-marker"] },
  { contains = ["decline-marker"] },
]

[[rules]]
id = "other_blocker"
state = "blocked"
priority = 20
visible_blocker = true
contains = ["approval-marker"]

[[rules]]
id = "activity"
state = "working"
priority = 10
visible_working = true
contains = ["activity-marker"]
"#,
        ));

        for (screen, state, rule) in [
            (
                "question-marker\n\naccept-marker\n",
                AgentState::Blocked,
                Some("question"),
            ),
            (
                "question-marker\ndecline-marker",
                AgentState::Blocked,
                Some("question"),
            ),
            ("question-marker", AgentState::Idle, None),
            ("accept-marker", AgentState::Idle, None),
            (
                "question-marker\none\ntwo\naccept-marker",
                AgentState::Idle,
                None,
            ),
            (
                "accept-marker\none\ntwo\nquestion-marker",
                AgentState::Idle,
                None,
            ),
            (
                "activity-marker\nquestion-marker",
                AgentState::Working,
                Some("activity"),
            ),
            (
                "activity-marker\nquestion-marker\naccept-marker",
                AgentState::Blocked,
                Some("question"),
            ),
            (
                "question-marker\napproval-marker",
                AgentState::Blocked,
                Some("other_blocker"),
            ),
        ] {
            let result = explain(Agent::Codex, screen);
            assert_eq!(result.state, state, "{screen:?}");
            assert_eq!(
                result.matched_rule.as_ref().map(|r| r.id.as_str()),
                rule,
                "{screen:?}"
            );
            assert_eq!(
                result.visible_blocker,
                state == AgentState::Blocked,
                "{screen:?}"
            );
            assert_eq!(
                result.visible_working,
                state == AgentState::Working,
                "{screen:?}"
            );
            assert!(!result.visible_idle, "{screen:?}");
        }
    });
}

#[test]
fn blocked_chooser_requires_every_regex_and_a_final_footer_alternative() {
    // Startup-chooser gates: header and footer wording can each have layout
    // variants, every top-level regex must match, and the footer must end the
    // bounded region so a later composer line makes the chooser stale.
    with_manifest_dirs("blocked-chooser-footer", || {
        write_local_codex(&rules_manifest(
            r#"
[[rules]]
id = "chooser"
state = "blocked"
priority = 30
region = "bottom_non_empty_lines(6)"
visible_blocker = true
contains = ["option-marker"]
regex = [
  'HEADER(?:!|[ \t]+·)',
  'persist\s+marker',
  '(?:OLD FOOTER|(?m:^[ \t]*)new footer(?: · [^\r\n]*)?)\s*\z',
]
"#,
        ));

        for (screen, matched) in [
            (
                "HEADER! 1\noption-marker\npersist marker\nOLD FOOTER   \n",
                true,
            ),
            (
                "  HEADER · 1\noption-marker\npersist\n  marker\n\n  new footer · hint\n\n\n",
                true,
            ),
            (
                "HEADER · 1\noption-marker\npersist marker\nnew footer",
                true,
            ),
            ("HEADER 1\noption-marker\npersist marker\nOLD FOOTER", false),
            ("HEADER! 1\npersist marker\nOLD FOOTER", false),
            ("HEADER! 1\noption-marker\nOLD FOOTER", false),
            (
                "HEADER! 1\noption-marker\npersist marker\nOLD FOOTER\ncomposer",
                false,
            ),
            (
                "HEADER · 1\noption-marker\npersist marker\nnew footer · hint\ncomposer",
                false,
            ),
            (
                "HEADER · 1\noption-marker\npersist marker\nsee new footer",
                false,
            ),
            (
                "HEADER! 1\none\ntwo\nthree\noption-marker\npersist marker\nOLD FOOTER",
                false,
            ),
        ] {
            let result = explain(Agent::Codex, screen);
            let expected = if matched {
                AgentState::Blocked
            } else {
                AgentState::Idle
            };
            assert_eq!(result.state, expected, "{screen:?}");
            assert_eq!(
                result.matched_rule.as_ref().map(|r| r.id.as_str()),
                matched.then_some("chooser"),
                "{screen:?}"
            );
            assert_eq!(result.visible_blocker, matched, "{screen:?}");
            assert_eq!(result.fallback_reason.is_some(), !matched, "{screen:?}");
        }
    });
}

#[test]
fn remote_manifest_loads_between_local_override_and_bundled() {
    with_manifest_dirs("remote-source", || {
        write_remote_codex(&remote_manifest("9999.01.01.1", "blocked", "remote-ready"));

        let explain = explain(Agent::Codex, "remote-ready");

        assert_eq!(explain.state, AgentState::Blocked);
        assert!(matches!(
            explain.source,
            Some(ManifestSource::Remote { .. })
        ));
        assert_eq!(explain.manifest_version.as_deref(), Some("9999.01.01.1"));
        assert_eq!(
            explain.cached_remote_version.as_deref(),
            Some("9999.01.01.1")
        );
    });
}

#[test]
fn fallback_explain_preserves_active_manifest_version() {
    with_manifest_dirs("fallback-version", || {
        write_remote_codex(&remote_manifest("9999.01.01.1", "blocked", "remote-ready"));

        let explain = explain(Agent::Codex, "ordinary prompt text");

        assert_eq!(explain.state, AgentState::Idle);
        assert_eq!(
            explain.fallback_reason.as_deref(),
            Some(DEFAULT_KNOWN_AGENT_IDLE_FALLBACK)
        );
        assert_eq!(explain.manifest_version.as_deref(), Some("9999.01.01.1"));
        assert!(matches!(
            explain.source,
            Some(ManifestSource::Remote { .. })
        ));
    });
}

#[test]
fn older_cached_remote_manifest_does_not_shadow_newer_bundled_manifest() {
    with_manifest_dirs("older-remote-bundled-fallback", || {
        write_remote_codex(&remote_manifest("2026.06.10.0", "blocked", "remote-ready"));

        let explain = explain(Agent::Codex, "remote-ready");

        assert!(matches!(explain.source, Some(ManifestSource::Bundled)));
        assert_eq!(
            explain.cached_remote_version.as_deref(),
            Some("2026.06.10.0")
        );
        assert!(explain
            .warning
            .as_deref()
            .is_some_and(|warning| warning.contains("older than bundled")));
    });
}

#[test]
fn local_override_shadows_cached_remote_manifest() {
    with_manifest_dirs("local-shadows-remote", || {
        write_remote_codex(&remote_manifest("9999.01.01.1", "blocked", "remote-ready"));
        write_local_codex(&local_manifest("idle", "local-ready"));

        let explain = explain(Agent::Codex, "local-ready");

        assert_eq!(explain.state, AgentState::Idle);
        assert!(matches!(explain.source, Some(ManifestSource::Override(_))));
        assert!(explain.local_override_shadowing_remote);
        assert_eq!(
            explain.cached_remote_version.as_deref(),
            Some("9999.01.01.1")
        );
    });
}

#[test]
fn invalid_local_override_falls_back_to_cached_remote_manifest() {
    with_manifest_dirs("invalid-local-remote-fallback", || {
        write_remote_codex(&remote_manifest("9999.01.01.1", "blocked", "remote-ready"));
        write_local_codex("id = ");

        let explain = explain(Agent::Codex, "remote-ready");

        assert_eq!(explain.state, AgentState::Blocked);
        assert!(matches!(
            explain.source,
            Some(ManifestSource::Remote { .. })
        ));
        assert!(explain.warning.is_some());
    });
}

#[test]
fn detection_uses_cached_manifest_until_explicit_reload() {
    with_manifest_dirs("cache-boundary", || {
        write_remote_codex(&remote_manifest("9999.01.01.1", "blocked", "cached-ready"));

        let cached = explain(Agent::Codex, "cached-ready");
        assert_eq!(cached.state, AgentState::Blocked);
        assert!(matches!(cached.source, Some(ManifestSource::Remote { .. })));
        assert_eq!(
            cached.matched_rule.as_ref().map(|rule| rule.id.as_str()),
            Some("test")
        );

        write_remote_codex_without_reload(&remote_manifest("9999.01.01.2", "working", "new-ready"));

        let unchanged = explain(Agent::Codex, "new-ready");
        assert_eq!(unchanged.state, AgentState::Idle);
        assert_eq!(
            unchanged.fallback_reason.as_deref(),
            Some(DEFAULT_KNOWN_AGENT_IDLE_FALLBACK)
        );
        assert_eq!(
            unchanged.cached_remote_version.as_deref(),
            Some("9999.01.01.1")
        );

        reload_manifests();

        let reloaded = explain(Agent::Codex, "new-ready");
        assert_eq!(reloaded.state, AgentState::Working);
        assert_eq!(
            reloaded.cached_remote_version.as_deref(),
            Some("9999.01.01.2")
        );
        assert_eq!(
            reloaded.matched_rule.as_ref().map(|rule| rule.id.as_str()),
            Some("test")
        );
    });
}

#[test]
fn compiled_rules_are_shared_until_manifest_reload() {
    with_manifest_dirs("shared-compiled-rules", || {
        write_remote_codex(&format!(
            "{}\nregex = ['^cached-[a-z]+$']\n",
            remote_manifest("9999.01.01.1", "blocked", "cached-ready")
        ));
        let first = load_manifest(Agent::Codex).unwrap();
        let second = load_manifest(Agent::Codex).unwrap();
        assert!(!first.compiled_rules.is_empty());
        assert_eq!(
            first.compiled_rules.as_ptr(),
            second.compiled_rules.as_ptr(),
            "cached loads must retain the same compiled rules and regex search caches"
        );

        write_remote_codex_without_reload(&format!(
            "{}\nregex = ['^new-[a-z]+$']\n",
            remote_manifest("9999.01.01.2", "working", "new-ready")
        ));
        let unchanged = load_manifest(Agent::Codex).unwrap();
        assert_eq!(
            first.compiled_rules.as_ptr(),
            unchanged.compiled_rules.as_ptr()
        );

        reload_manifests_for_agents(&[Agent::Codex]);
        let reloaded = load_manifest(Agent::Codex).unwrap();
        let shared_reload = load_manifest(Agent::Codex).unwrap();
        assert_ne!(
            first.compiled_rules.as_ptr(),
            reloaded.compiled_rules.as_ptr()
        );
        assert_eq!(
            reloaded.compiled_rules.as_ptr(),
            shared_reload.compiled_rules.as_ptr()
        );
        assert!(compiled_rule_matches(
            &first.compiled_rules[0],
            "cached-ready"
        ));
        assert!(!compiled_rule_matches(
            &first.compiled_rules[0],
            "new-ready"
        ));
        assert_eq!(
            explain(Agent::Codex, "new-ready").state,
            AgentState::Working
        );

        std::thread::scope(|scope| {
            for _ in 0..4 {
                let reloaded = &reloaded;
                scope.spawn(move || {
                    let loaded = load_manifest(Agent::Codex).unwrap();
                    assert_eq!(
                        loaded.compiled_rules.as_ptr(),
                        reloaded.compiled_rules.as_ptr()
                    );
                    for _ in 0..8 {
                        assert_eq!(detect(Agent::Codex, "new-ready").state, AgentState::Working);
                    }
                });
            }
        });
    });
}

#[test]
fn osc_regions_use_separate_inputs_and_share_rule_priority() {
    with_manifest_dirs("osc-regions", || {
        write_local_codex(&rules_manifest(
            r#"
[[rules]]
id = "screen"
state = "idle"
priority = 10
region = "whole_recent"
visible_idle = true
contains = ["screen-marker"]

[[rules]]
id = "title"
state = "working"
priority = 20
region = "osc_title"
visible_working = true
regex = ['^title-marker$']

[[rules]]
id = "progress"
state = "blocked"
priority = 30
region = "osc_progress"
visible_blocker = true
regex = ['^progress-marker$']
"#,
        ));
        for (screen, title, progress, state, rule) in [
            ("screen-marker", "", "", AgentState::Idle, "screen"),
            (
                "screen-marker",
                "title-marker",
                "",
                AgentState::Working,
                "title",
            ),
            (
                "screen-marker",
                "title-marker",
                "progress-marker",
                AgentState::Blocked,
                "progress",
            ),
            (
                "screen-marker title-marker progress-marker",
                "",
                "",
                AgentState::Idle,
                "screen",
            ),
        ] {
            let input = DetectionInput {
                screen,
                osc_title: title,
                osc_progress: progress,
            };
            let result = explain_with_input(Agent::Codex, input);
            assert_eq!(result.state, state);
            assert_eq!(
                result
                    .matched_rule
                    .as_ref()
                    .map(|matched| matched.id.as_str()),
                Some(rule)
            );
            let detection =
                crate::detect::detect_agent_with_osc(Some(Agent::Codex), screen, title, progress);
            assert_eq!(detection.state, state);
            assert_eq!(detection.visible_idle, state == AgentState::Idle);
            assert_eq!(detection.visible_working, state == AgentState::Working);
            assert_eq!(detection.visible_blocker, state == AgentState::Blocked);
        }
        let swapped = explain_with_input(
            Agent::Codex,
            DetectionInput {
                screen: "",
                osc_title: "progress-marker",
                osc_progress: "title-marker",
            },
        );
        assert!(swapped.matched_rule.is_none());
    });
}

#[test]
fn skip_rule_suppresses_state_update_without_visible_state_evidence() {
    with_manifest_dirs("skip-rule", || {
        write_local_codex(&rules_manifest(
            r#"
[[rules]]
id = "activity"
state = "working"
priority = 10
visible_working = true
contains = ["activity-marker"]

[[rules]]
id = "overlay"
state = "unknown"
priority = 20
skip_state_update = true
contains = ["overlay-marker"]
"#,
        ));
        let screen = "activity-marker overlay-marker";
        let result = explain(Agent::Codex, screen);
        assert_eq!(result.state, AgentState::Unknown);
        assert!(result.skip_state_update);
        assert_eq!(
            result.skipped_update_reason.as_deref(),
            Some("matched_rule:overlay")
        );
        assert!(!result.visible_idle);
        assert!(!result.visible_working);
        assert!(!result.visible_blocker);
        assert!(detect(Agent::Codex, screen).skip_state_update);
    });
}

#[test]
fn screen_regions_extract_structure_without_classifying_agent_state() {
    for (screen, spec, expected) in [
        ("old\n\nnew\n", "bottom_lines(2)", "\nnew\n"),
        (
            "before\n› input\nafter\n",
            "after_last_prompt_marker",
            "after\n",
        ),
        (
            "before\n› input\nafter\n",
            "before_current_prompt_marker",
            "before\n",
        ),
        (
            "before\n› input\nafter\n",
            "whole_recent_without_current_prompt_marker",
            "",
        ),
        (
            "no marker\n",
            "whole_recent_without_current_prompt_marker",
            "no marker\n",
        ),
        (
            "• old\n■ latest\n› input\n",
            "current_prompt_block_marker",
            "■ latest",
        ),
        (
            "• old\n■ latest\n› input\n",
            "after_current_prompt_block_marker",
            "■ latest\n› input\n",
        ),
        ("› old\n• new\n", "current_prompt_block_marker", ""),
        (
            "above\n\n───\nbody\n───\nfooter\n",
            "above_prompt_box",
            "above\n\n",
        ),
        (
            "above\n\n───\nbody\n───\nfooter\n",
            "last_non_empty_above_prompt_box",
            "above",
        ),
        (
            "above\n───\nbody\n───\nfooter\n",
            "prompt_box_body",
            "body\n",
        ),
        (
            "above\n───\nbody\n───\nfooter\n",
            "after_last_horizontal_rule",
            "footer\n",
        ),
    ] {
        assert_eq!(
            region(
                DetectionInput {
                    screen,
                    osc_title: "",
                    osc_progress: ""
                },
                spec
            ),
            expected,
            "region={spec}"
        );
    }
}

#[test]
fn all_bundled_manifests_parse_and_validate() {
    for agent in Agent::SCREEN_MANIFEST_AGENTS {
        assert!(
            bundled_manifest(agent).is_some(),
            "missing bundled manifest for {}",
            agent_label(agent)
        );
    }
}

#[test]
fn manifest_validation_rejects_unknown_fields_empty_rules_invalid_regions_and_regexes() {
    assert!(parse_manifest(
        r#"
id = "codex"

[[rules]]
id = "typo"
state = "working"
contain = ["Working"]
"#
    )
    .is_err());
    assert!(parse_manifest(
        r#"
id = "codex"

[[rules]]
id = "empty"
state = "working"
"#
    )
    .is_err());
    assert!(parse_manifest(
        r#"
id = "codex"

[[rules]]
id = "bad_region"
state = "working"
region = "after_last_promt_marker"
contains = ["Working"]
"#
    )
    .is_err());
    assert!(parse_manifest(
        r#"
id = "codex"

[[rules]]
id = "bad_regex"
state = "working"
regex = ["["]
"#
    )
    .is_err());
    assert!(parse_manifest(
        r#"
id = "codex"

[[rules]]
id = "bad_nested_regex"
state = "working"
any = [{ line_regex = ["["] }]
"#
    )
    .is_err());
}

#[test]
fn manifest_validation_keeps_skip_rules_neutral() {
    assert!(parse_manifest(
        r#"
id = "codex"

[[rules]]
id = "bad_skip_state"
state = "idle"
skip_state_update = true
contains = ["menu"]
"#
    )
    .is_err());
    assert!(parse_manifest(
        r#"
id = "codex"

[[rules]]
id = "bad_skip_visible"
state = "unknown"
skip_state_update = true
visible_blocker = true
contains = ["menu"]
"#
    )
    .is_err());
}

#[test]
fn manifest_validation_rejects_excessive_rule_count() {
    let mut manifest = String::from(
        r#"
id = "codex"
"#,
    );
    for index in 0..129 {
        manifest.push_str(&format!(
            r#"
[[rules]]
id = "rule_{index}"
state = "idle"
contains = ["ready"]
"#
        ));
    }
    assert!(parse_manifest(&manifest).is_err());
}

#[test]
fn manifest_validation_rejects_excessive_gate_depth() {
    let manifest = r#"
id = "codex"

[[rules]]
id = "deep"
state = "idle"
contains = ["ready"]
all = [
  { contains = ["1"], all = [
    { contains = ["2"], all = [
      { contains = ["3"], all = [
        { contains = ["4"], all = [
          { contains = ["5"], all = [
            { contains = ["6"], all = [
              { contains = ["7"], all = [
                { contains = ["8"], all = [
                  { contains = ["9"] },
                ] },
              ] },
            ] },
          ] },
        ] },
      ] },
    ] },
  ] },
]
"#;
    assert!(parse_manifest(manifest).is_err());
}

#[test]
fn manifest_validation_rejects_excessive_matchers() {
    let matchers = (0..33)
        .map(|index| format!(r#""m{index}""#))
        .collect::<Vec<_>>()
        .join(", ");
    let manifest = format!(
        r#"
id = "codex"

[[rules]]
id = "many"
state = "idle"
contains = [{matchers}]
"#
    );
    assert!(parse_manifest(&manifest).is_err());
}

#[test]
fn bottom_non_empty_lines_uses_bottom_occurrence_for_repeated_text() {
    let content = "marker\nold\n\nmiddle\nmarker\nnew\n";
    assert_eq!(
        region(
            DetectionInput {
                screen: content,
                osc_title: "",
                osc_progress: ""
            },
            "bottom_non_empty_lines(2)"
        ),
        "marker\nnew\n"
    );
}

#[test]
fn top_non_empty_lines_uses_top_occurrence_for_repeated_text() {
    let content = "\nmarker\nold\n\nmiddle\nmarker\nnew\n";
    assert_eq!(
        region(
            DetectionInput {
                screen: content,
                osc_title: "",
                osc_progress: ""
            },
            "top_non_empty_lines(2)"
        ),
        "\nmarker\nold\n"
    );
}

#[test]
fn top_non_empty_lines_requires_a_canonical_positive_bounded_count() {
    let name = "top_non_empty_lines";
    assert!(validate_region_name(&format!("{name}(1)")).is_ok());
    assert!(validate_region_name(&format!("{name}({})", u16::MAX)).is_ok());
    for count in ["0", "01", "+1", "65536", "999999999999999999999999"] {
        assert!(
            validate_region_name(&format!("{name}({count})")).is_err(),
            "{name} accepted invalid count {count}"
        );
    }
}

#[test]
fn top_non_empty_lines_requires_engine_three_when_declared() {
    let manifest = r#"
id = "codex"
version = "1"
min_engine_version = 2

[[rules]]
id = "background"
state = "working"
region = " top_non_empty_lines(1) "
contains = ["active"]
"#;
    assert!(parse_manifest(manifest).is_err());
}

#[test]
fn anchored_idle_chrome_requires_empty_body_and_final_footer() {
    // Synthetic chrome exercises the engine contract without freezing a
    // harness's current screen wording or bundled rule identifiers.
    with_manifest_dirs("anchored-idle-chrome", || {
        write_local_codex(&rules_manifest(
            r#"
[[rules]]
id = "ready"
state = "idle"
visible_idle = true
region = "whole_recent"
regex = ['(?m)^(?:BODY(?: placeholder)?\r?\n){2,}MODE [^\r\n]+\r?\nBORDER\r?\nFOOTER(?:\r?\n[ \t]*)*\z']
not = [
  { contains = ["busy-marker"] },
  { contains = ["interrupt-marker"] },
  { contains = ["dialog-marker"] },
]
"#,
        ));
        let ready = "BODY\nBODY\nMODE model\nBORDER\nFOOTER";
        for screen in [
            ready.to_string(),
            format!("completed output\n{ready}\n\n"),
            ready.replace("BODY\nBODY", "BODY\nBODY placeholder\nBODY"),
            ready.replace('\n', "\r\n"),
        ] {
            assert!(explain(Agent::Codex, &screen).visible_idle, "{screen:?}");
        }
        for screen in [
            ready.replace("BODY\nBODY", "BODY\nBODY typed input"),
            ready.replace("BODY\nBODY", "BODY"),
            ready.replace("BORDER\n", ""),
            ready.replace("FOOTER", ""),
            format!("{ready}\nlater output"),
            "ordinary output".to_string(),
        ] {
            let result = explain(Agent::Codex, &screen);
            assert!(!result.visible_idle, "{screen:?}");
            assert!(result.matched_rule.is_none(), "{screen:?}");
        }
        // A veto outside the bottom ten lines must still suppress visible idle.
        for marker in ["busy-marker", "interrupt-marker", "dialog-marker"] {
            let screen = format!("{marker}\n{}{ready}", "output\n".repeat(20));
            let result = explain(Agent::Codex, &screen);
            assert!(!result.visible_idle, "{screen:?}");
            assert!(result.matched_rule.is_none(), "{screen:?}");
        }
    });
}

#[test]
fn visible_activity_and_blockers_outrank_persistent_idle_chrome() {
    with_manifest_dirs("idle-chrome-priority", || {
        write_local_codex(&rules_manifest(
            r#"
[[rules]]
id = "ready"
state = "idle"
priority = 50
visible_idle = true
contains = ["prompt-marker"]

[[rules]]
id = "active"
state = "working"
priority = 100
visible_working = true
regex = ['(?i)\binterrupt-marker\b']

[[rules]]
id = "authorization"
state = "blocked"
priority = 300
visible_blocker = true
contains = ["dialog-marker"]
"#,
        ));
        for (screen, state) in [
            ("prompt-marker", AgentState::Idle),
            ("prompt-marker INTERRUPT-MARKER", AgentState::Working),
            ("prompt-marker dialog-marker", AgentState::Blocked),
            (
                "prompt-marker interrupt-marker dialog-marker",
                AgentState::Blocked,
            ),
        ] {
            let result = explain(Agent::Codex, screen);
            assert_eq!(result.state, state, "{screen:?}");
            assert_eq!(result.visible_idle, state == AgentState::Idle);
            assert_eq!(result.visible_working, state == AgentState::Working);
            assert_eq!(result.visible_blocker, state == AgentState::Blocked);
        }
    });
}

#[test]
fn persistent_prompt_screen_guards_prevent_title_idle_bypass() {
    // Synthetic runtime controls verify cross-region precedence. A veto on
    // one idle rule alone must not leave another idle source able to win.
    with_manifest_dirs("screen-guards-title-idle", || {
        write_local_codex(&rules_manifest(
            r#"
[[rules]]
id = "title_ready"
state = "idle"
priority = 100
region = "osc_title"
visible_idle = true
regex = ['\S']

[[rules]]
id = "screen_ready"
state = "idle"
priority = 200
visible_idle = true
regex = ['(?m)^EMPTY COMPOSER\nMODEL FOOTER\s*\z']
not = [{ contains = ["activity-marker"] }, { contains = ["question-marker"] }]

[[rules]]
id = "screen_busy_guard"
state = "working"
priority = 450
visible_working = true
all = [{ line_regex = ['^EMPTY COMPOSER$'] }]
contains = ["activity-marker"]

[[rules]]
id = "screen_question_guard"
state = "blocked"
priority = 650
visible_blocker = true
all = [{ line_regex = ['^EMPTY COMPOSER$'] }]
contains = ["question-marker"]

[[rules]]
id = "title_activity"
state = "working"
priority = 1050
region = "osc_title"
visible_working = true
contains = ["title-busy-marker"]
"#,
        ));
        let chrome = "EMPTY COMPOSER\nMODEL FOOTER";
        for title in ["", "static-title"] {
            for (signals, state) in [
                ("", AgentState::Idle),
                ("activity-marker", AgentState::Working),
                ("question-marker", AgentState::Blocked),
                ("activity-marker question-marker", AgentState::Blocked),
            ] {
                let screen = format!("{signals}\n{}{chrome}", "output\n".repeat(20));
                let result = explain_with_input(
                    Agent::Codex,
                    DetectionInput {
                        screen: &screen,
                        osc_title: title,
                        osc_progress: "",
                    },
                );
                assert_eq!(result.state, state, "{screen:?}, {title:?}");
                assert_eq!(result.visible_idle, state == AgentState::Idle);
                assert_eq!(result.visible_working, state == AgentState::Working);
                assert_eq!(result.visible_blocker, state == AgentState::Blocked);
                if !signals.is_empty() {
                    assert!(result
                        .evaluated_rules
                        .iter()
                        .any(|rule| { rule.id == "screen_ready" && !rule.matched }));
                }
            }
        }
        let result = explain_with_input(
            Agent::Codex,
            DetectionInput {
                screen: chrome,
                osc_title: "title-busy-marker",
                osc_progress: "",
            },
        );
        assert_eq!(result.state, AgentState::Working);
        assert!(!result.visible_idle);
    });
}

#[test]
fn current_footer_activity_outvotes_idle_independently_of_row_count() {
    // QL-366: exercise region and priority semantics with synthetic controls.
    // A composer and a footer can coexist with active background work; do not
    // depend on a CLI's task labels, prompt glyphs, or bundled rule priorities.
    with_manifest_dirs("current-footer-activity", || {
        write_local_codex(&rules_manifest(
            r#"
[[rules]]
id = "composer"
state = "idle"
priority = 10
visible_idle = true
contains = ["composer-marker"]

[[rules]]
id = "background"
state = "working"
priority = 20
region = "after_last_horizontal_rule"
visible_working = true
contains = ["tray-marker"]
line_regex = ['^job-\d+ active$']

[[rules]]
id = "human"
state = "blocked"
priority = 30
region = "bottom_non_empty_lines(3)"
visible_blocker = true
contains = ["accept-marker", "reject-marker"]

[[rules]]
id = "review"
state = "working"
priority = 40
region = "bottom_non_empty_lines(3)"
visible_working = true
line_regex = ['^review-marker$']
"#,
        ));
        for count in [1, 4, 16, 64] {
            let rows = (0..count)
                .map(|i| format!("job-{i} active\n"))
                .collect::<String>();
            let screen = format!("composer-marker\n────\ntray-marker\n{rows}footer-marker\n");
            let working = explain(Agent::Codex, &screen);
            assert_eq!(working.state, AgentState::Working, "{count} rows");
            assert!(working.visible_working);
            assert!(!working.visible_idle);
            let blocked = explain(
                Agent::Codex,
                &format!("{screen}accept-marker reject-marker\n"),
            );
            assert_eq!(blocked.state, AgentState::Blocked);
            assert!(blocked.visible_blocker);
            let review = explain(
                Agent::Codex,
                &format!("{screen}accept-marker reject-marker\nreview-marker\n"),
            );
            assert_eq!(review.state, AgentState::Working);
            assert!(review.visible_working);
            assert!(!review.visible_blocker);
        }
        for screen in [
            "tray-marker\njob-1 active\n────\ncomposer-marker\nfooter-marker\n",
            "composer-marker\n────\ntray-marker\njob-1 complete\nfooter-marker\n",
            "composer-marker\n────\njob-1 active\nfooter-marker\n",
        ] {
            assert_eq!(explain(Agent::Codex, screen).state, AgentState::Idle);
        }
    });
}

#[test]
fn non_skipping_unknown_overlay_clears_visible_idle_evidence() {
    // QL-366: overlays may intentionally publish unknown instead of retaining
    // an old settled state. Verify the engine's contract without agent screens.
    with_manifest_dirs("non-skipping-overlay", || {
        write_local_codex(&rules_manifest(
            r#"
[[rules]]
id = "composer"
state = "idle"
priority = 10
visible_idle = true
contains = ["composer-marker"]

[[rules]]
id = "overlay"
state = "unknown"
priority = 20
contains = ["change-marker", "close-marker"]
"#,
        ));
        let result = explain(Agent::Codex, "composer-marker change-marker close-marker");
        assert_eq!(result.state, AgentState::Unknown);
        assert!(!result.skip_state_update);
        assert!(!result.visible_idle);
        assert!(!result.visible_working);
        assert!(!result.visible_blocker);
        assert_eq!(
            explain(Agent::Codex, "composer-marker change-marker").state,
            AgentState::Idle
        );
    });
}

#[test]
fn line_regions_preserve_crlf_unicode_boundaries() {
    for separator in ["\n", "\r\n"] {
        let screen = ["α", "────", "middle", "────", "footer"].join(separator);
        let lines: Vec<_> = screen.lines().collect();
        for (index, line) in lines.iter().enumerate() {
            let offset = line_start_offset(&screen, &lines, index);
            assert!(screen.is_char_boundary(offset));
            assert!(screen[offset..].starts_with(line));
        }
        assert_eq!(
            line_start_offset(&screen, &lines, lines.len()),
            screen.len()
        );
        assert_eq!(
            bottom_non_empty_lines(&screen, 2),
            format!("────{separator}footer")
        );
        assert_eq!(bottom_lines(&screen, 2), format!("────{separator}footer"));
    }
    let screen = "α\r\n────\n\r\nfooter\r\n";
    assert_eq!(bottom_non_empty_lines(screen, 2), "────\n\r\nfooter\r\n");
    assert_eq!(bottom_non_empty_lines(screen, 1), "footer\r\n");
    assert_eq!(bottom_non_empty_lines("", 2), "");
}

// QL-416 explicitly requests captured-screen regressions for named dialogs.
#[test]
fn ql416_named_permissions_and_exact_extraction() {
    let cases = [
        (
            Agent::Muse,
            "muse",
            include_str!("../fixtures/muse/provost-approval.txt"),
            "command_permission_prompt",
            vec!["once", "deny"],
        ),
        (
            Agent::Antigravity,
            "antigravity",
            include_str!("../fixtures/agy-1.3.5/command-100.txt"),
            "command_permission_prompt",
            vec!["once", "conversation", "persistent", "deny"],
        ),
        (
            Agent::Antigravity,
            "antigravity",
            include_str!("../fixtures/agy-1.3.5/command-60.txt"),
            "command_permission_prompt",
            vec!["once", "conversation", "persistent", "deny"],
        ),
        (
            Agent::Antigravity,
            "antigravity",
            include_str!("../fixtures/agy-1.3.5/file-access-100.txt"),
            "file_access_dialog",
            vec!["once", "persistent", "deny"],
        ),
        (
            Agent::Antigravity,
            "antigravity",
            include_str!("../fixtures/agy-1.3.5/file-access-60.txt"),
            "file_access_dialog",
            vec!["once", "persistent", "deny"],
        ),
    ];
    for (agent, name, fixture, expected, scopes) in cases {
        for root in ["src/detect/manifests", "distribution/agent-detection"] {
            let manifest = std::fs::read_to_string(format!("{root}/{name}.toml")).unwrap();
            let loaded = loaded_manifest(
                parse_manifest(&manifest).unwrap(),
                ManifestSource::Bundled,
                None,
                None,
                false,
            )
            .unwrap();
            for screen in [
                fixture.to_string(),
                fixture.replace('\n', "\r\n"),
                fixture.replace("> 1.", "  1.").replace("  3.", "> 3."),
            ] {
                let result = evaluate_loaded_manifest(
                    agent,
                    DetectionInput {
                        screen: &screen,
                        osc_title: "",
                        osc_progress: "",
                    },
                    loaded.clone(),
                    false,
                );
                assert_eq!(result.state, AgentState::Blocked);
                assert_eq!(result.matched_rule.as_ref().unwrap().id, expected);
                assert!(result.visible_blocker);
                let dialog = super::super::dialog::parse(
                    agent_label(agent),
                    expected,
                    region(
                        DetectionInput {
                            screen: &screen,
                            osc_title: "",
                            osc_progress: "",
                        },
                        &result.matched_rule.as_ref().unwrap().region,
                    ),
                )
                .unwrap();
                assert_eq!(
                    dialog
                        .options
                        .iter()
                        .map(|o| o.scope.as_str())
                        .collect::<Vec<_>>(),
                    scopes
                );
                assert!(dialog.target_text.contains(if name == "muse" {
                    "$ cd /tmp/ql363"
                } else if expected == "file_access_dialog" {
                    "/Users/kyle/Repos/herdr/Cargo.toml"
                } else {
                    "printf ql390-command-probe"
                }));
                if expected == "command_permission_prompt" && name == "antigravity" {
                    assert_eq!(dialog.target_text, "   printf ql390-command-probe");
                    assert_eq!(dialog.options[0].label, "Yes, run command");
                    assert_eq!(dialog.options[3].label, "No, cancel");
                    if fixture.contains("commands\nthat") {
                        assert_eq!(dialog.options[1].label, "Yes, and always allow in this conversation for commands\nthat start with 'printf'");
                    }
                }
                if name == "muse" {
                    assert!(dialog.target_text.ends_with("    v4.err"));
                    assert_eq!(dialog.options[0].label, "Yes, proceed (y)");
                    assert_eq!(
                        dialog.options[1].label,
                        "No, and tell Muse Code what to do differently (esc)"
                    );
                }
                assert!(dialog.raw_text.contains(&dialog.question));
                let mut enriched = result;
                enriched.permission_dialog = Some(dialog.clone());
                assert_eq!(
                    explain_to_json_value(&enriched)["permission_dialog"]["target_text"],
                    dialog.target_text
                );
            }
            // Required controls are AND gates; ordinary prose and old dialogs
            // followed by a new composer cannot claim these precise names.
            for screen in [fixture.replace("1. Yes,", "1. Previously,"), format!("{fixture}\n────────────────────────────────────────────────────────────\n>\n────────────────────────────────────────────────────────────\n? for shortcuts\n")] {
                let result = evaluate_loaded_manifest(agent, DetectionInput { screen: &screen, osc_title: "", osc_progress: "" }, loaded.clone(), false);
                assert_ne!(result.matched_rule.as_ref().map(|r| r.id.as_str()), Some(expected));
            }
        }
    }
}

#[test]
fn ql416_reconstructed_network_and_tool_dialogs() {
    // These are explicitly reconstructed, not claims of live CLI compatibility.
    for (fixture, rule, target) in [
        (
            include_str!("../fixtures/ql416-dialogs/network-reconstructed.txt"),
            "network_permission_prompt",
            "https://example.com/ql416",
        ),
        (
            include_str!("../fixtures/ql416-dialogs/tool-reconstructed.txt"),
            "tool_permission_prompt",
            "example.read_resource",
        ),
    ] {
        for loaded in agy_manifests() {
            let explain = explain_agy(&loaded, fixture);
            assert_eq!(explain.matched_rule.as_ref().unwrap().id, rule);
            let input = DetectionInput {
                screen: fixture,
                osc_title: "",
                osc_progress: "",
            };
            let dialog = super::super::dialog::parse(
                "agy",
                rule,
                region(input, &explain.matched_rule.as_ref().unwrap().region),
            )
            .unwrap();
            assert!(dialog.target_text.contains(target));
            assert_eq!(
                dialog
                    .options
                    .iter()
                    .map(|o| o.scope.as_str())
                    .collect::<Vec<_>>(),
                ["unknown", "unknown", "deny"]
            );
            let missing = fixture.replace("Requesting permission for:", "Earlier output:");
            assert!(super::super::dialog::parse(
                "agy",
                rule,
                region(
                    DetectionInput {
                        screen: &missing,
                        osc_title: "",
                        osc_progress: ""
                    },
                    &explain.matched_rule.as_ref().unwrap().region,
                )
            )
            .is_none());
        }
    }
}

#[test]
fn horizontal_rule_region_preserves_crlf_byte_boundaries() {
    for ending in ["\n", "\r\n"] {
        let screen = format!("prior{ending}─────{ending}body{ending}");
        assert_eq!(after_last_horizontal_rule(&screen), format!("body{ending}"));
        assert_eq!(after_last_horizontal_rule("prior\r\n─────"), "");
    }
}

// Supporting profile for per-pane rule evaluation; no timing CI threshold.
#[test]
#[ignore]
fn ql416_detection_scale_profile() {
    for (agent, manifest, fixture) in [
        (
            Agent::Muse,
            include_str!("../manifests/muse.toml"),
            include_str!("../fixtures/muse/provost-approval.txt"),
        ),
        (
            Agent::Antigravity,
            include_str!("../manifests/antigravity.toml"),
            include_str!("../fixtures/agy-1.3.5/command-60.txt"),
        ),
    ] {
        let candidate = parse_manifest(manifest).unwrap();
        let mut baseline = candidate.clone();
        baseline.rules.retain(|rule| {
            !matches!(
                rule.id.as_str(),
                "command_permission_prompt"
                    | "network_permission_prompt"
                    | "tool_permission_prompt"
            )
        });
        if let Some(file) = baseline
            .rules
            .iter_mut()
            .find(|r| r.id == "file_access_dialog")
        {
            file.priority = 315;
            file.region = "bottom_non_empty_lines(20)".to_string();
            file.regex.clear();
        }
        let screen = format!("{}{fixture}", "ordinary transcript output\n".repeat(100));
        for panes in [1, 15] {
            for (label, manifest) in [
                ("baseline", baseline.clone()),
                ("candidate", candidate.clone()),
            ] {
                let loaded =
                    loaded_manifest(manifest, ManifestSource::Bundled, None, None, false).unwrap();
                let input = DetectionInput {
                    screen: &screen,
                    osc_title: "",
                    osc_progress: "",
                };
                for _ in 0..20 {
                    std::hint::black_box(evaluate_loaded_manifest(
                        agent,
                        input,
                        loaded.clone(),
                        false,
                    ));
                }
                let start = std::time::Instant::now();
                for _ in 0..200 {
                    for _ in 0..panes {
                        std::hint::black_box(evaluate_loaded_manifest(
                            agent,
                            input,
                            loaded.clone(),
                            false,
                        ));
                    }
                }
                eprintln!(
                    "QL-416 {} {label} panes={panes} us/poll={:.2}",
                    agent_label(agent),
                    start.elapsed().as_secs_f64() * 1_000_000.0 / 200.0
                );
            }
        }
    }
}

#[test]
fn ql416_muse_command_body_cannot_become_options() {
    let fixture = include_str!("../fixtures/muse/provost-approval.txt");
    let start = fixture.find("  $ ").unwrap();
    let end = fixture.find("\n› 1.").unwrap();
    for command in [
        "  $ grep Navigate src/",
        "  $ cat <<'EOF'\n1. Yes, allow\n1. Yes, proceed (y)\n2. No, fake option\nNavigate\nEOF",
    ] {
        let screen = format!("{}{}\n{}", &fixture[..start], command, &fixture[end..]);
        for loaded in [
            include_str!("../manifests/muse.toml"),
            include_str!("../../../distribution/agent-detection/muse.toml"),
        ]
        .map(|m| {
            loaded_manifest(
                parse_manifest(m).unwrap(),
                ManifestSource::Bundled,
                None,
                None,
                false,
            )
            .unwrap()
        }) {
            for screen in [
                screen.clone(),
                screen
                    .replace("following command?", "following\ncommand?")
                    .replace("what to do differently", "what to do\ndifferently")
                    .replace("defaults in /permissions", "defaults in\n/permissions"),
            ] {
                let input = DetectionInput {
                    screen: &screen,
                    osc_title: "",
                    osc_progress: "",
                };
                let explain = evaluate_loaded_manifest(Agent::Muse, input, loaded.clone(), false);
                let matched = explain.matched_rule.as_ref().unwrap();
                assert_eq!(matched.id, "command_permission_prompt");
                let dialog = super::super::dialog::parse(
                    "muse",
                    &matched.id,
                    region(input, &matched.region),
                )
                .unwrap();
                assert_eq!(dialog.target_text, command);
                assert_eq!(
                    dialog
                        .options
                        .iter()
                        .map(|o| (o.number.as_str(), o.scope.as_str()))
                        .collect::<Vec<_>>(),
                    [("1", "once"), ("2", "deny")]
                );
                assert!(dialog.options[0].selected);
            }
            for screen in [
                fixture.replace("  2. No,", "unrelated transcript row\n  2. No,"),
                fixture
                    .lines()
                    .map(|line| format!("> {line}\n"))
                    .collect::<String>(),
            ] {
                let explain = evaluate_loaded_manifest(
                    Agent::Muse,
                    DetectionInput {
                        screen: &screen,
                        osc_title: "",
                        osc_progress: "",
                    },
                    loaded.clone(),
                    false,
                );
                assert_ne!(
                    explain.matched_rule.as_ref().map(|r| r.id.as_str()),
                    Some("command_permission_prompt")
                );
            }
        }
    }
}

#[test]
fn ql416_agy_reason_is_not_part_of_any_target() {
    for (fixture, rule) in [
        (
            include_str!("../fixtures/agy-1.3.5/command-100.txt"),
            "command_permission_prompt",
        ),
        (
            include_str!("../fixtures/agy-1.3.5/file-access-100.txt"),
            "file_access_dialog",
        ),
        (
            include_str!("../fixtures/ql416-dialogs/network-reconstructed.txt"),
            "network_permission_prompt",
        ),
        (
            include_str!("../fixtures/ql416-dialogs/tool-reconstructed.txt"),
            "tool_permission_prompt",
        ),
    ] {
        let question = match rule {
            "command_permission_prompt" => "Run this command?",
            "file_access_dialog" => "Allow access to this file?",
            "network_permission_prompt" => "Allow access to this URL?",
            _ => "Allow calling this tool?",
        };
        let screen = fixture.replace(
            question,
            &format!("Reason: policy explanation\n  wrapped explanation\n\n{question}"),
        );
        for loaded in agy_manifests() {
            let input = DetectionInput {
                screen: &screen,
                osc_title: "",
                osc_progress: "",
            };
            let explain = explain_agy(&loaded, &screen);
            let matched = explain.matched_rule.as_ref().unwrap();
            assert_eq!(matched.id, rule);
            let dialog =
                super::super::dialog::parse("agy", rule, region(input, &matched.region)).unwrap();
            assert!(!dialog.target_text.contains("Reason:"));
            assert!(!dialog.target_text.contains("explanation"));
            assert!(dialog.raw_text.contains("Reason:"));
        }
    }
}
