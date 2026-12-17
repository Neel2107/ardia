GOAL (Neel, Ardia maintainer): every view in Ardia draws from the design system, so one fix to a shared primitive or token applies everywhere. An inventory found 266 places that bypass it without the lint noticing. S0 (now merged) added the shared variants and tokens they need. Your job: migrate one slice of feature code onto them and delete the bespoke styling.

SETUP
- Repo: https://github.com/Neel2107/ardia.git (remote name `neel2107`); upstream `ardia-browser/ardia` is read-only. Create a worktree from `neel2107/ds/slice-base` (head a6f0132f9a) on the branch named in your task. Never touch any other checkout or branch.
- Read `.claude/skills/ardia-design-system/SKILL.md` and `AGENTS.md` first. Read the S0 APIs: `crates/ardia-theme/src/motion.rs` (`duration::*`, `ease::*`), `crates/ardia-theme/src/tokens/{opacity,agent,group_palette,card_brand,sidebar_roles,switcher}.rs`, `crates/ardia-ui/src/primitives/tokens/typography.rs` (`TextRole`, 15 roles), `primitives/controls/{buttons.rs,buttons/badge_face.rs,choice_card.rs,tabs.rs}`, `primitives/list.rs` (`ListRowDensity::Option`, `group_box`, `group_well`, `empty_line`), `primitives/shapes.rs` (`Avatar`).
- The findings for your slice are listed in your task, by category:
  1. hand-rolled or restyled controls -> the canonical primitive or variant;
  2. duplicate components -> the shared one;
  3. raw colours / literal alphas / literal shadows -> palette roles, `opacity::*`, `shadow::*` / `contact_shadows`;
  4. local easing fns and raw durations -> `ardia_theme::motion::{ease, duration}` (motion-only consts; telemetry, debounce and timeout consts stay);
  5. hand-built text styles (`text_size` + `font_weight` + `line_height` matching a role) -> `TextRole::X.apply(el)`.
  Search your files for more of the same; fix them all.

RULES
- Value-preserving by default: pick the token whose value equals today's literal. When no token matches, choose the nearest token and list the change (old -> new, file:line) in your report. Never invent a one-off token; if a new role is truly needed, add it once to the theme with a role name and say why.
- Delete the old local consts, helpers and colour tables you replace. No dead code.
- No code comments anywhere (enforced by `node apps/browser/src/conventions.test.mjs`). No attribution lines in commits. Never force-push.
- Touch only the files your task owns, plus `tools/lint-rules/ratchet.txt`, `scripts/gpui-design-baseline.json`, `tools/lint-rules/pending.txt` / `allow.txt` (only to remove your files' entries) and test files for your slice.
- Lower the guards as you go: run `bash scripts/lint-patterns.sh --update-ratchet` (it only lowers counts) and drop your files' lines from the baseline JSON and pending.txt when they reach zero.

CHECKS (Linux; use `CARGO_TARGET_DIR=/home/neel/ardia-ds-target CARGO_BUILD_JOBS=2`, stop and report if `df -h ~` shows under 10 GB free)
- `cargo test -p ardia-ui -p ardia-theme --lib --config profile.dev.package.ardia-ui.opt-level=0 --config profile.dev.package.ardia-ui.debug=0 --config profile.dev.package.ardia-theme.codegen-units=<your number>`
- `cargo clippy --locked --no-deps -p ardia-ui -p ardia-theme --all-targets -- -D warnings`
- `node apps/browser/src/conventions.test.mjs`, `node scripts/gpui-invariants.test.mjs`, `ARDIA_DESIGN_BASE=74b65b9bd2 bash scripts/lint-patterns.sh --test` (0 errors)
- Known: `tests::strip_leading_edge::a_tab_scrolled_partly_past_the_strips_leading_edge_dissolves_instead_of_being_cut` fails on Linux at the base commit; ignore it unless your task says to fix it. Any other failure is yours.
- Add tests only where a behaviour changes (contrast, alignment); a pure token swap needs no new test.

DELIVER: commit (message says what moved where and lists every visible value change) and push your branch to `neel2107`. No PR, no issue.
REPORT: SHA; per finding: migrated to what, or left and why; every visible value change (old -> new, file:line); ratchet/baseline counts before -> after for your files; check results; anything that needs a new primitive variant.
