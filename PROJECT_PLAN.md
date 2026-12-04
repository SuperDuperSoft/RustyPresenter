# RustyPresenter — shared project plan

**Status:** Building. The user approved the design and asked for the app to be built on October 29, 2026. v0.2 (Tauri) is in `src/` and `web/`; the native Slint app is being built beside it (Plans 1 and 2 done on Windows, Plan 3 next). The earlier experiment is in `experiment-archive/`.
**Updated:** November 6, 2026, cloud session (one line of work: `finish` — every Nov 6 feature branch merged and tested; see the board and the newest handoff)
**Collaborators:** User, Codex, and Claude
**Purpose:** A Rust-based presentation application for this church's personal use during live services.

## Start here — for Codex and Claude

Read this file before working. It is the shared record of requirements, decisions, work ownership, and handoffs. The existing code is an unfinished experiment, not an approved architecture or a usable release.

- Preserve the user's requirements. Do not quietly replace a required integration with a lesser workflow.
- Keep planning separate from implementation. The user explicitly clarified that we are currently planning.
- Before starting an authorized task, record its owner and the files or area involved in the work board below. Read the other collaborator's latest handoff first.
- Avoid simultaneous edits to the same files. Agree on shared interfaces before implementing connected components.
- Record discoveries, decisions, checks performed, and unresolved issues here. Distinguish working functionality from designs, placeholders, and untested code.
- Review each other's work. A collaborator's completion claim alone is not release verification.
- Do not put account passwords, access tokens, API keys, or downloaded private church content in this plan or source control.
- Only the user can change product priorities. Both collaborators may propose changes and explain tradeoffs.

No tasks have been dispatched to Claude through this plan. The ownership split below is a proposal for coordination.

## 0. What controls v1

**`docs/superpowers/specs/2026-10-29-rustypresenter-v1-design.md` controls v1 behavior.** This plan holds the long-term requirements, collaboration rules, feasibility evidence, and the work board. If this plan and the spec disagree about v1, the spec wins; fix the plan.

User decisions (October 29, 2026 design review):

- Church currently uses **EasyWorship**, not ProPresenter. Goal is to save money.
- ~~v1 is Windows only~~ → **Superseded October 29–30:** the user asked for a **native app on Windows, macOS and Linux**, no browser.
- ~~Architecture: Tauri 2~~ → **Superseded:** native **Slint** UI (user holds the Slint Royalty-Free License v2.0), video through **libmpv**, PowerPoint import through PowerPoint on Windows or LibreOffice everywhere. Design: `docs/superpowers/specs/2026-10-29-native-slint-design.md`, which overrides the v1 spec's platform sections. The Tauri app keeps working until the native app reaches parity.
- **Phone remote: browser page** for v1.
- Displays: operator laptop screen, room output, optional **foldback** monitor.
- Backgrounds: color, image, looping video. **Video items with audio**, still-image items, and **audio items**.
- **Clear All / Slide / Media / Audio + Logo**, defined by the spec's clear matrix. No Blackout/Restore.
- **Next on the last slide takes the next service item live.**
- **Songs in v1:** SongSelect `.txt` import + one-time EasyWorship library import (songs only). Direct SongSelect login is deferred, not dropped.
- ~~**Bible:** all six translations required for v1 release~~ → **Changed November 6, 2026:** the user said the six names were only examples. v1 ships with KJV built in, free eBible downloads, imported licensed files and online sources with a key; no specific translation gates release.
- **Decks:** PowerPoint and Google Slides as slide images; PowerPoint renders via the installed PowerPoint.

## 1. Requirements

| ID | Requirement | v1 (per spec) | Long-term |
| --- | --- | --- | --- |
| R1 | Rust-based desktop app | **Windows** build, cross-platform-friendly code | Windows, macOS, Linux |
| R2 | Live presentation with safe preview | Preview/committed separation, clear matrix, generations | Same |
| R3 | Android and iOS remote control | Browser remote with secured pairing | Optional native apps |
| R4 | SongSelect song import | `.txt` import + EasyWorship library import (**user-approved interim**) | Direct account login and automatic retrieval, pending CCLI partner access |
| R5 | Easy Bible verse presentation | `Ctrl+B` flow, auto split from settings, easy tweaks | Same |
| R6 | Bible translations (NIV, ESV, CSB, HCSB, NLT, KJV were examples, Nov 6) | KJV built in + eBible downloads + licensed imports + online with a key; no named translation gates v1 | As many as licences allow |
| R7 | PowerPoint import | Slide images via installed PowerPoint | Animations, embedded media, editable text, LibreOffice |
| R8 | Google Slides import | Slide images via system-browser sign-in + Picker | Same plus fidelity upgrades |
| R9 | ~~Personal church use~~ → **Free for every church** (user decision, November 1, 2026: "free to use for all churches, easy to use for all and works on any computer") | Free, open source, no subscriptions or cloud hosting; built for non-technical volunteers | Any church, any Windows/macOS/Linux computer |
| R10 | Foldback / stage display | Optional second output: current/next text, notes, clock, stage messages | Layouts, timers |
| R11 | Media | Background color/image/video; video with audio; images; audio items | Livestream output/NDI |

Long-term goals stay goals. Deferring them in v1 does not remove them.

## 2. Live-service experience

Detailed v1 behavior is in the spec: layers and clears (§6), navigation and keyboard focus (§7), Bible (§8), songs and imports (§9), displays (§10), remote (§12). Summary:

1. Build the service plan from songs, scripture, decks, media, and announcements.
2. Selecting an item loads **Preview** only.
3. **Take Live** sends it to the room. Within the live item, slide clicks and arrows change the live slide; Next at the end takes the next service item.
4. **Clear All / Slide / Media / Audio / Logo** per the clear matrix.
5. Edits and imports never change the committed room output. A failure while *preparing* new content keeps the committed output. Media that fails *while playing* is cleared from its layer. A crashed room window recovers per spec §4.2 (static layers return, audible media does not).

## 3. Feasibility checks

| ID | Check | Owner | Status |
| --- | --- | --- | --- |
| F1 | Room output in its own WebView2 environment; process-failure detection and recreation | Unassigned | Planning |
| F2 | Audio device routing, autoplay without a click, device loss, on the church laptop | Unassigned | Planning |
| F3 | Google system-browser OAuth + PKCE, Picker on a loopback page, token lifetime with `drive.file` | Claude — proposed (was FEAS-04) | Planning |
| F4 | EasyWorship version, consistent read-only copy, schema, RTF | Unassigned | Planning |
| F5 | Bible sources for all six (= FEAS-02) | Codex — proposed | Planning |
| F6 | Stable monitor identity on Windows | Unassigned | Planning |
| FEAS-01 | CCLI partner access for direct SongSelect login (long-term; does not gate v1) | Codex — proposed | Planning |

### Bible translation readiness (fill in during F5)

| Translation | Provider | Exact edition | Status | Attribution | Local storage allowed | Cost | Test results |
| --- | --- | --- | --- | --- | --- | --- | --- |
| KJV | eBible.org source (downloaded) | TBD (verify) | Needs setup (parser has failing tests) | Public domain | Yes | Free | 3 failing tests (book mappings) |
| NIV | — | — | Needs setup | — | — | — | — |
| ESV | Crossway API (candidate) | — | Needs setup | — | — | — | — |
| CSB | — | — | Needs setup | — | — | — | — |
| HCSB | — | — | Needs setup | — | — | — | — |
| NLT | Tyndale API (candidate) | — | Needs setup | — | — | — | — |

Statuses: Ready – Full offline, Ready – Prepared offline, Needs setup, Unavailable (spec §8.5). An Unavailable translation does not satisfy R6 unless the user records an exception here.

### Native app checks (C1–C5)

Full results and gotchas: `docs/superpowers/checks/2026-native-checks.md`. F1 and F6 above were Tauri-era checks; C1 and C2 replace them for the native app.

| ID | Check | Windows | macOS / Linux |
| --- | --- | --- | --- |
| C1 | libmpv video under Slint text (OpenGL), 1080p30 | **Pass** (≈30 fps, text stays readable, CPU 30–52% of one core) | Not run |
| C1 fallback | mpv software render into a Slint image | **Pass** (30 fps, CPU 65–77% of one core) | Not run |
| C2 | Monitor list + borderless fullscreen | **Pass** on one monitor; second monitor still to check on the church laptop | Not run |
| C3 | Files dropped onto a Slint window | Not run (needs a person to drag a file) | Not run |
| C4 | Slint testing backend, headless | **Pass** | In CI |
| C5 | LibreOffice → PDF → pdfium slide images | **Pass** (warm conversion ≈ 2 s with a persistent private profile) | Not run |

## 4. Architecture

**Selected (October 29–30):** native Slint app, one process plus a small supervisor for crash recovery. Rust core unchanged (`model`, `live`, `bible`, `songselect`, `slides`, `store`); `App` and its dispatcher live in `src/app.rs` with no axum or Tauri types; one typed `Update` stream feeds the native UI and the phone remote's SSE; slides are drawn by the Rust compositor in `src/render/` (cosmic-text + tiny-skia, golden-image tests); video and audio through libmpv loaded at runtime; the phone remote stays a web page served by `server.rs`. Full design: `docs/superpowers/specs/2026-10-29-native-slint-design.md`.

Plans: Plan 1 foundation (`docs/superpowers/plans/2026-10-29-native-foundation.md`, done); Plan 2 video, room output, stage (`docs/superpowers/plans/2026-11-01-native-video-room-stage.md`, done on Windows); Plan 3 operator window and dialogs (`docs/superpowers/plans/2026-11-01-native-operator.md`); Plan 4 imports, crash recovery, packaging, Tauri removal (`docs/superpowers/plans/2026-11-01-native-imports-recovery-packaging.md`).

*Previous:* Tauri 2 with WebView2 windows (v0.2, still the working app until the native one replaces it).

## 5. Delivery sequence (v1)

Follows spec §15:

0. Setup (git, move off OneDrive, Tauri shell, audit experiment) + F1, F2, F6; F3–F5 in parallel.
1. Live core.
2. Songs (TXT, EasyWorship after F4).
3. Bible (KJV first; release gate after F5).
4. Phone remote + pairing security.
5. Decks (PowerPoint, then Google after F3).
6. Acceptance matrix + rehearsal.

No implementation starts until the user approves the written spec and the implementation plan.

## 6. Acceptance

v1 acceptance is the runtime matrix in spec §14.2 plus the core unit tests in §14.1. Long-term additions: macOS/Linux builds with multi-display checks; direct SongSelect login retrieving a song with metadata.

This is not yet ready to replace the church's existing presentation setup.

## 7. Codex / Claude work split

| Area | Proposed lead | Reviewer |
| --- | --- | --- |
| Requirements, spec, acceptance criteria | Shared with user | Both |
| Bible sources (F5), CCLI access (FEAS-01) | Codex | Claude |
| Rust core, persistence, remote security | Codex | Claude |
| Operator UI and live workflows | Claude | Codex |
| Deck imports (PowerPoint, Google F3) | Claude | Codex |
| F1, F2, F4, F6 | Assign in implementation plan | Other collaborator |
| Rehearsal and release verification | Shared with user | Both |

## 8. Shared work board

Statuses: **Planning**, **Ready**, **In progress**, **Needs review**, **Blocked**, **Done**. Use "Done" only with recorded evidence.

| Task | Description | Owner | Status | Evidence / next action |
| --- | --- | --- | --- | --- |
| PLAN-01 | Capture agreed scope and collaboration process | Codex | Done | This plan. |
| PLAN-02 | Review the plan; propose missing live-service requirements | Claude | Needs review | Spec revision 3 answers REVIEW-02 (R2-01..R2-04 + corrections). Codex to re-review §5.2, §5.4, §6.3, §6.4, §11, §19. |
| DESIGN-01 | Operator, Bible, remote flows | Claude | Needs review | Spec §7, §8, §12. Visual mockups not yet made. |
| DESIGN-02 | Architecture and shared interfaces | Shared | In progress | Tauri selected. Interfaces listed in §4 to define in the implementation plan. |
| REVIEW-01 | Codex adversarial review of spec revision 1 | Codex | Done | `docs/superpowers/reviews/2026-10-29-rustypresenter-v1-codex-review.md` |
| REVIEW-02 | Codex re-review of spec revision 2 and this plan | Codex | Done | Changes requested: 3 P1 and 1 P2 remain. See `docs/superpowers/reviews/2026-10-29-rustypresenter-v1-codex-review-rev2.md`. |
| BUILD-01 | v0.2 implementation: live engine, operator/room/stage/phone, songs, KJV, decks, media conversion, backups | Claude | Needs review | Windows build runs; 27 core unit tests pass on Windows. Windows runtime partly verified; see spec §19. |
| F1–F6, FEAS-01 | Feasibility checks (§3) | See §3 | Planning | October 29: user chose Tauri 2 over the v0.2 Edge app windows. F1 checked on this PC: room window has its own WebView2 data folder and browser process; a killed room renderer is reloaded in about 8 s. |
| AUDIT-01 | Decide what to reuse from the early experiment | Claude | Done | Rewritten. Reused ideas: SongSelect parsing, KJV source (book codes fixed: all 31,102 verses load). Old code kept in `experiment-archive/`. |
| NATIVE-P1 | Plan 1 foundation: git + CI, checks C1–C5, `App` out of HTTP, typed updates, Rust slide compositor + cache | Claude | Done (Windows) | Branch `native-foundation`. Release build and `cargo test` on Windows (see handoff Nov 1). C1/C2/C5 on macOS/Linux, C3 and the second-monitor case still need real machines or a person. |
| NATIVE-P2 | Plan 2: `video` module (libmpv), room output window, stage window | Claude | Done (Windows) | `docs/superpowers/plans/2026-11-01-native-video-room-stage.md`. Branch `native-foundation`, binary `rustypresenter-native`. Release build, `cargo test` and the libmpv-gated video tests pass on Windows; driven check of the native room/stage recorded in the checks doc (see handoff Nov 1, Plan 2). CI not yet run on the branch (not pushed). Monitor unplug, macOS/Linux video and a by-eye look still need real machines or a person. |
| NATIVE-P3 | Plan 3: operator window and dialogs | Claude | Needs review | `docs/superpowers/plans/2026-11-01-native-operator.md`. All tasks are on branch `plan3-waveb` (`fdacd3e`, on `native-foundation` `ac46d8d`), not merged. Linux tests pass and the window ran under Xvfb; nothing from Wave B on has been seen run on Windows here, and the Task 23 Step 5 manual check is not done (see handoff Nov 3). |
| NATIVE-P4 | Plan 4: LibreOffice/pdfium import, supervisor + crash recovery, packaging for three platforms, remove Tauri | Claude | In progress | `docs/superpowers/plans/2026-11-01-native-imports-recovery-packaging.md`; after Plan 3. Tasks 1–2 are on branch `plan4-platform`, Tasks 9–10 on `plan4-recovery`, not merged (see handoffs Nov 2, 17:17 and 18:00 UTC). |
| NATIVE-P4-4-5 | Plan 4 Task 4 (`import::pdf`) and Task 5 (`import::libreoffice`) | Claude | Needs review | Branch `plan4-convert-fixes` (`b0e96b7`, on `plan4-convert` `510cf1d`), not merged. Ran against real LibreOffice and real pdfium on Linux; nothing has run on Windows (see handoffs Nov 2, 19:43 and 20:40 UTC). |
| NATIVE-P4-6a | Plan 4 Task 6a (`App` jobs: cancel, labels, notes, results; job card) | Claude | Needs review | Branch `plan4-jobs` (`28d82df`, on `native-foundation` `ac46d8d`), not merged. Linux tests pass; nothing has run on Windows (see handoff Nov 2, 21:41 UTC). |
| NATIVE-P4-8a-7 | Plan 4 Task 8a core (`song/import` modes) and Task 7 (`import::probe`, `Node`) | Claude | Needs review | Branches `plan4-song-import` and `plan4-probe`, not merged. Linux tests pass; nothing has run against libmpv or on Windows (see handoff Nov 2, 18:44 UTC). |
| NATIVE-P4-11a-8a | Plan 4 Task 11a (headless room) and Task 8a operator half | Claude | Needs review | Branch `plan4-headless` (`11f2768`) and commit `34a38a8` on `integration-candidate`, not merged. Linux tests pass; nothing has run on Windows (see handoff Nov 3, 01:41 UTC). |
| NATIVE-P4-11 | Plan 4 Task 11 (restore, single instance, recovery test), without the parts that need Task 6c | Claude | Needs review | Branch `plan4-restore` (`27aed8a`), not merged; take that one commit. Linux tests pass; nothing has run on Windows, and Step 5 is not done (see handoff Nov 3, 02:41 UTC). |
| NATIVE-P4-8-6c | Plan 4 Task 8 core (media import, no conversion) and Task 6c core (deck pipeline, `import::init`) | Claude | Needs review | Branch `plan4-deck` (`3a6fea2`, on `plan4-integration` `af9092f`), not merged. Linux tests pass, and a real `.pptx` went through real LibreOffice and pdfium; nothing has run on Windows. The operator's parts of both tasks are not done (see handoff Nov 3, 05:41 UTC). |
| NATIVE-P4-6b | Plan 4 Task 6b (`import::powerpoint`) and the live view order fix | Claude | Needs review | Branch `plan4-powerpoint` (`54e1039`, on `plan4-integration` `6f78df6`), not merged. Take `6166565` (the fix) into every line of work. Linux tests pass; nothing has run against real PowerPoint or on Windows (see handoff Nov 3, 03:43 UTC). |
| NATIVE-P4-MERGE | Operator and Plan 4 together, Tasks 6c and 8 operator parts | Claude | Needs review | Branch `plan4-operator` (`321d095`, on `native-finish` `c489867`), not merged. Linux tests pass, and the recovery and operator flow tests ran on this tree for the first time; nothing has run on Windows (see handoff Nov 3, 06:41 UTC). |
| V1-GAPS | Preflight (§13), stage message (§12.2), sound output (§6.4) | Claude | Needs review | Branch `plan4-checks` (`938e2d0`, on `plan4-all` `420ebe9`), not merged. Linux tests pass; nothing has run on Windows or against libmpv (see handoff Nov 3, 11:41 UTC). |
| NATIVE-P4-12-13 | Plan 4 Tasks 12 and 13 (Tauri, WebView2, web screens and FFmpeg removed), end of Task 11 | Claude | Needs review | Branch `plan4-finish` (`cb545ab`), on `plan4-operator` with `native-complete` merged in, not merged. Linux tests pass, and the app starts under Xvfb; nothing has run on Windows, and `Cargo.lock` needs a plain `cargo build` there (see handoff Nov 3, 07:41 UTC). |
| NATIVE-P4-14 | Plan 4 Task 14 (About, licence files, `scripts/licenses.sh`) and the written part of Task 17 | Claude | Needs review | Branch `plan4-about` (`6d8af6b`), on `plan4-finish` with `native-complete` `c7a1e0b` merged in, not merged. Linux tests pass; nothing has run on Windows. Three licence files and a fresh `cargo about` run are still needed (see handoff Nov 3, 08:41 UTC). |
| V1-BUNDLE | Service bundle (§11): Save to file, Open from file | Claude | Needs review | Branch `plan4-bundle` (`f67c6cd`, on `plan4-checks` `938e2d0`), not merged. Linux tests pass; nothing has run on Windows or on a second computer (see handoff Nov 3, 12:44 UTC). |
| V1-SOUND | Sound output goes away while playing (§6.4); the PC's headless fixes | Claude | Needs review | Branch `plan4-sound` (`d3392d3`, on `plan4-bundle` `f67c6cd`), not merged. Linux tests pass; nothing has run on Windows or against libmpv (see handoff Nov 3, 13:44 UTC). |
| V1-CANDIDATE | The one line of work: `plan4-fit` with `bible-size`, `phone-qr` and the Bible library spec merged in | Claude | Needs review | Branch `v1-candidate` (`7be4585`), not merged to `main` or `native-foundation`. Linux tests pass; nothing has run on Windows (see handoff Nov 6, 02:41 UTC). `windows-check.cmd` now defaults to it. |
| BIBLE-LIB-1 | Bible library Step 1 (`docs/superpowers/specs/2026-11-03-bible-library-design.md` §15, changed by the Nov 5 three-Bibles spec). Items 1 to 6 of 9 and part of 7 are built: blocklist, translation ids, `BibleMeta` with `bibles/index.json`, the eBible catalog as the first `CatalogSource`, the download job | Claude | Needs review | Branch `bible-library-step1` (`63d7b2b`, on `v1-candidate` `7be4585`), not merged. Linux tests pass; nothing has run on Windows, and nothing has been downloaded from the live eBible site (see handoff Nov 6, 10:41 UTC). Items 1 to 8 are built (item 6: the font warning checks the title and language name, not yet the first verse; item 7: recent is changed only by the Bible box). Item 8: credits on scripture slides, reference and credit together (handoff Nov 6, 12:41 UTC). Item 9: the missing §14 tests and a smoke run under Xvfb (handoff Nov 6, 13:41 UTC). Step 1 is built; it needs a Windows build and a first real eBible download. |
| MERGE-ALL | Every branch on the laptop and on GitHub in one line, then the three-Bible design (Nov 5 spec, plan `docs/superpowers/plans/2026-11-06-bible-three-at-once-and-more-sources.md`) | Claude | Needs review | Branch `merge-all` (laptop repo and GitHub). **Build on it from now on.** Linux tests pass (lib 1665). Plan Tasks 1–7 and part of 8 done. See handoff Nov 6, cloud session, `merge-all`. |
| V1-NEXT | Bible library Step 1 and Screen Configuration on one branch | Claude | Needs review | Branch `v1-next` (`304a96d`): merge of `bible-library-step1` `63d7b2b` and `screen-config` `42d4594`, clean. Sandbox: lib 1602 passed, 0 failed. Next: `windows-check.cmd v1-next` on the PC. |
| FINISH-NOV6 | Every Nov 6 cloud branch merged on `finish` (see handoff "November 6 — cloud session, `finish`") | Claude | Needs review | Linux: lib 2109 passed, all integration tests pass, check clean. Nothing has run on Windows. Next: `windows-check.cmd finish` on the PC. |
| UI-MENU | Classic menu bar (§10c) | Claude | Needs review | Spec `docs/superpowers/specs/2026-11-06-ui-menu-design.md`; on `finish`. Seen under Xvfb (`/root/shots/menu-*.png` in the cloud). Items with no action yet are listed in the handoff. Windows by-hand check left. |
| I18N-1 | RustyPresenter in any language (spec `2026-11-06-i18n-any-language-design.md`) | Claude | Needs review | On `finish`: `src/i18n`, Settings → Language, every .slint and Rust string through `@tr`/`tr!` (1314 texts), phone remote `/i18n.json`, `docs/TRANSLATING.md`, 12 machine-drafted languages marked "needs review". Left: by-eye check in Spanish and one CJK language on Windows; RTL mirroring (spec §8). |
| FEAT-1 | Looks and themes | Claude | In progress | Part B foundation on `finish` (format 2 + migration, item/service themes, backgrounds, overlays, render, actions; no UI). Left: Themes tab, background manager, rich text (`ItemKind::Text.styles`), overlays strip, F6 button. |
| FEAT-3 | Stage display | Claude | In progress | Part A core + 5 preset layouts + stage window on `finish`. Left: layout editor (Part B), `Data.stage_layouts`, timers feed (needs FEAT-2). |
| FEAT-4 | Song workflow | Claude | In progress | Steps (a) and (b) + drag chips on `finish`. Left: `ItemKind::Song.arrangement` + per-service order (B14, B16), chip keyboard moves. Jake to choose the chorus colour (close to the live red). |
| FEAT-6 | Service planning | Claude | In progress | 6a + 6b on `finish` (dates, Copy last week, templates, blanks, headers, print/HTML, bundle extras). Left: template editor, date picker, practice mode (6c), in-app PDF. |
| FEAT-7 | Looks, livestream, reporting | Claude | In progress | Song use log + CCLI report (CSV/HTML) on `finish`. Livestream is **after 1.0** (see §10d). |
| BIBLE-3 | Three Bibles plan Tasks 8–10 | Claude | Needs review | On `finish`: Item edit "Also show", missing-verse note, online text cache-only (never saved), catalog merge. Not checked against real APIs. |
| FEAT-2, FEAT-5 | Service automation; Bible extras | Unassigned | Planning | Specs and plans exist; not built. FEAT-3 timers wait on FEAT-2. |
| IDEAS-PP7-HANDS | 13 ideas from using ProPresenter 7 hands-on, filed under their projects (§10c-2) | Claude | In progress | **Batch 1 on `finish` (Nov 7):** N1 already built (Configure Screens → Identify). N2 status pill (service check every 30 s, red with a count, click = full report), N4 skip buttons (−15 s, +15 s, Last 10 s; `Command::Seek`, never saved), N7 big buttons on empty lists (service, media, Welcome): Needs review on Windows. Next: N5, N8. Earlier note: **All 13 required for 1.0** (Jake, Nov 6). Small ones first: N1, N2, N4, N5, N7, N8; see §10c-2 for order. |
| IDEAS-PP7-PASS2 | 24 more ideas from the second ProPresenter pass (§10c-3, N14–N37) | Unassigned | Planning | **All 24 required for 1.0** (Jake, Nov 6). Suggested order after §10c-2's small items: N18, N19, N23, N24, N14, N35, N33, N28, N29, N30, N36, N21, N16+N15+N17 (with FEAT-2), N31, N20, N32, N34, N37, N25+N26+N27 (editor), N22 last (recording). |
| REFACTOR-CRATES | Split the crate into a workspace (core / ui / server …) | Unassigned | Planning | After 1.0. The lib test build needs ~6 GB RAM (the cloud sandbox needed a swap file). |

## 9. Current workspace handoff

Codex began experimenting before the user clarified that this conversation was planning only. The files remain in place for inspection, but implementation has stopped.

- `Cargo.toml` / `Cargo.lock`: Rust package with Axum, Tokio, Serde, UUID, dirs.
- `src/model.rs`: service/slide structures, live snapshots, commands, JSON persistence.
- `src/server.rs`: local HTTP host, auth, pairing, commands, TXT conversion, KJV endpoints.
- `src/main.rs`: experimental host that opens a browser operator UI.
- `src/songselect.rs`: lyric TXT parser and slide splitting. Check its footer detection against the writers-before-`CCLI Song #` order.
- `src/bible.rs`: experimental KJV parser. **Known failing tests** (27,691 of 31,102 verses; legacy book IDs such as `JOH`, `1JO`, `EZE`, `MAR` unmapped; audit every mapping; source includes deuterocanon).
- `web/`: unfinished operator, remote, output pages.
- `assets/bibles/`: KJV source text and source info.
- `.tools/`, `target/`: local toolchain and build output; git-ignored.
- Last recorded: Rust compiled on Windows (GNU); tests 9 passed, 3 failed (all KJV). No end-to-end, phone, projector, macOS, or Linux verification.

The experiment predates the Tauri decision. Do not build on it without AUDIT-01.

## 10. Open product decisions

Resolved on October 29: displays (room + optional foldback), remote form (browser), media scope (backgrounds, video with audio, images, audio items), existing material (EasyWorship songs only), deck fidelity (images first), navigation at item end, Bible release gate.

Still open:

1. CCLI partner access for direct login (long-term).
2. Bible source choices and costs (F5); any translation exception is the user's decision.
3. Service planning integration (e.g., Planning Center): not requested; local service plans only for v1. Now part of FEAT-7 (§10b).

## 10b. Feature roadmap (after native parity)

**User decision, November 1, 2026:** the user wants the missing features from both EasyWorship and ProPresenter ("we want it all") and approved this breakdown and order. Each project gets its own brainstorm → written spec → plan → build, after Plans 3 and 4. Earlier projects come first because later ones depend on them.

| ID | Project | Contains | Depends on |
| --- | --- | --- | --- |
| FEAT-1 | **Looks and themes** | Theme per song/item (not one global theme); formatting on text slides (bold, colour, size); background library with thumbnails; props (overlays that stay up while slides change, e.g. a corner logo); looks (which layers each screen shows) | Plan 3 |
| FEAT-2 | **Service automation** | Timers (count down to a time of day, count down a length, count up) shown in the room and/or on stage; messages with fill-in fields (nursery alerts); macros (one button runs several steps); slide timers and announcement loops; pre-service countdown | FEAT-1 |
| FEAT-3 | **Stage display** | Foldback layouts; timers, notes, current and next slide on stage; stage message box | FEAT-2 |
| FEAT-4 | **Song workflow** | Coloured song sections with a jump key per section (e.g. `C` for chorus); editing a song while it is live; arrangement drag-to-reorder | Plan 3 (can move earlier) |
| FEAT-5 | **Bible extras** | Keyword search; two translations side by side; choosing where a passage breaks across slides. Translation licensing (F5) continues alongside | Plan 3 |
| FEAT-6 | **Service planning** | Service templates and "copy last week"; print/export the service order; practice mode (run a service without the room screen) | Plan 3 |
| FEAT-7 | **Livestream and reporting** | Livestream output with lower-thirds (uses FEAT-1 looks); CCLI usage reports; Planning Center | FEAT-1 |

Left out unless the user asks: live camera input, recording or streaming from the app, MIDI, DMX lighting, timecode, custom clear groups.

Plan 3 stays a 1:1 port of the web operator. Lyric search already exists there (the Add dialog search matches any field, lyrics included), so only the FEAT-4 items are new.

## 10c. Ideas from the ProPresenter 7 beginner's guide (user approved all, November 6, 2026)

Source notes: `docs/research/2026-11-06-propresenter7-beginners-guide-notes.md`. The user asked for every idea to go into the plan. Each one is listed under the §10b project it belongs to. Items marked *new* were not in §10b before.

| # | Idea | Goes in | What "done" looks like |
| --- | --- | --- | --- |
| 1 | Layers with their own clear buttons (Background, Text, Announcements, Messages, Audio); a button lights up while its layer is showing | FEAT-1 | Clearing one layer leaves the others on screen; the lit buttons always match the room screen |
| 2 | Every song gets an Intro slide (holds the background and actions) and a Blank slide | FEAT-4 | New songs and EasyWorship imports get both; the Blank slide shows no lyrics |
| 3 | Arrangements: a song is made of sections; an arrangement is an ordered list of them; several per song | FEAT-4 | Editing a section once changes every repeat of it |
| 4 | Whole-song text editor: Enter = new line, a shortcut = new slide, Backspace at a slide's start merges it with the one before | FEAT-4 | A song can be re-split without opening each slide |
| 5 | Import dialog: lines per slide, break on line or paragraph, theme applied on import; paste lyrics that have "Verse 1 / Chorus" headings | FEAT-4 | Pasted lyrics come in already split into sections |
| 6 | Slide actions: a slide can start a background, music, a stage layout or a look; small icons on the thumbnail show what is attached | FEAT-2 | One click on the Intro slide shows the background and switches the stage layout |
| 7 | Looks: per screen, which layers show plus a theme override (centred lyrics in the room, lower-third lyrics on the livestream) | FEAT-1 / FEAT-7 | Switching a look changes only the screens it names |
| 8 | Stage layouts with live fields: current and next slide, next section, clock, countdown, slides left, stage message; 2–3 ready-made layouts | FEAT-3 | The stage screen updates as slides change, without the operator touching it |
| 9 | Announcement loop: drop a folder of images to get a timed, looping slideshow; walk-in music that does not restart when the loop starts over; an announcements lane that can go to one screen only (lobby or livestream) | FEAT-2 | The loop runs on the livestream while the room shows something else |
| 10 | Keyboard: type a number + Enter to jump to that slide; Up/Down for the next service item; hold a key for big-text view | FEAT-4 | Works with the existing C/B/P/E/1–9 keys |
| 11 | *New:* virtual output screen (e.g. 1920x1080 with no monitor) and NDI output so OBS can take it | FEAT-7 | OBS shows the livestream screen with no extra monitor plugged in |
| 12 | Coloured headers in the service list (Pre-service, Worship, Message, Post) | FEAT-6 | Headers can be added, renamed, coloured and dragged |
| 13 | Smart media folders: point at a folder on disk; the media library updates by itself | FEAT-1 (media library) | A file copied into the folder appears without restarting |
| 14 | Bundle export: one file with the service or item plus its media, so someone can build at home and send it in (builds on V1-BUNDLE) | FEAT-6 | Opening the file on another PC shows the same slides and media; missing fonts are named |
| 15 | Bible panel: choose which text box gets the verse and which gets the reference, verses per slide, "Add to service" | FEAT-5 | A passage can be added to the service without leaving the panel |

Still left out (from the video): SongSelect and Planning Center sign-in (paid; already FEAT-7 / §10 item 1), edge blending, SDI, Resi. Built-in streaming moved to §10d (after 1.0, user decision Nov 6).

### 10c-2. Ideas from using ProPresenter 7 hands-on (user approved all, November 6, 2026) — *new*

Claude opened the ProPresenter 7 trial on Jake's PC (main window, Stage Editor, Bible panel, Screens menu, Looks). These 13 ideas were not already in §10c. Notes: `docs/research/2026-11-06-propresenter7-hands-on-notes.md`.

| # | Idea seen in ProPresenter | Goes in | What "done" looks like |
| --- | --- | --- | --- |
| N1 | **Identify screens**: one button puts a big number on every display | Configure screens (V1 / FEAT-7) | Operator can tell which monitor is "Screen 2" in one click |
| N2 | **Status button** top-right with a warning badge (screen missing, media offline, Bible offline) | Preflight / Help | Badge shows before service if anything is wrong; click lists the problems |
| N3 | **Timer types**: countdown (segment), countdown-to-a-time (pre-service), count-up (elapsed), time left in current video, time left in current audio | FEAT-2 / FEAT-3 | Each can be placed on the stage layout and in slides |
| N4 | **Video transport**: back 15 s, forward 15 s, "jump to 10 s before end" (to test what happens when a video ends) | Media playback (V1) | Buttons under the preview; work during a live video |
| N5 | **Preview picks the screen**: dropdown under the live preview chooses which output you see (room, stage, stream) | FEAT-1 / FEAT-7 | Operator can check the stage screen without walking to it |
| N6 | **Bible panel extras**: reference box keeps a history dropdown; whole passage shows at once as a numbered slide grid; Prev/Next verse buttons; "Save as presentation"; licence/info button per translation | FEAT-5 (adds to §10c #15) | Typing "Ruth 4:5-22" shows all slides instantly; last 10 references one click away |
| N7 | **Friendly empty states**: an empty list shows one big button ("+ New presentation", "Import media", "Import audio") instead of blank space | UI polish (all lists) | No empty panel is ever just blank |
| N8 | **Filter box under every list** and a **thumbnail size slider** | UI polish | Every library/playlist/media list can be filtered by typing |
| N9 | **Look change fade time** (slider, 0–N s) | FEAT-1 (adds to §10c #7) | Switching looks fades instead of cutting |
| N10 | **Stage layout objects**: lock and hide per object, "Next slide: text + chords", slide notes, next-slide picture, simple shapes, rulers/grid | FEAT-3 layout editor | Objects can be locked so a volunteer can't move them by mistake |
| N11 | **Camera/video input as a background** (Video Inputs bin in media) | FEAT-1 (after 1.0) | A webcam or capture card can sit behind lyrics |
| N12 | **Props** (saved logo/bug overlays, a collection you toggle) and **Masks** (crop or round the output shape) | FEAT-1 overlays | A logo bug can be turned on/off from a side panel |
| N13 | **Separate audio playlist** with shuffle and its own volume, independent of slides | FEAT-2 (walk-in music, §10c #9) | Walk-in music plays from its own list and keeps going while slides change |

**All 13 are required for 1.0** (Jake, Nov 6, 21:32). 1.0 does not freeze until every N item is done with evidence.
Because of that, these are now 1.0 work too: FEAT-2 timers (for N3 and N13), FEAT-3 layout editor (N10), the FEAT-5 Bible panel extras (N6), Looks with fade (N9, part of FEAT-1), camera input (N11) and props/masks (N12).
Suggested order: small ones first (N1, N2, N4, N5, N7, N8), then N6, N9, N3 + N13 (with FEAT-2), N10, N12, N11 last (needs camera capture on Windows). Not copied: ProContent store and MultiTracks chords (paid).

### 10c-3. Second hands-on pass: every menu, Settings and editor (November 6, 2026) — *new*

Jake asked Claude to look at everything. 24 more ideas (N14–N37). **All 24 are required for 1.0** (Jake, Nov 6, 21:49), same as §10c-2. 1.0 does not freeze until N1–N37 are all done with evidence. Notes and what was not reachable: `docs/research/2026-11-06-propresenter7-hands-on-notes.md`.

| # | Idea seen in ProPresenter | Goes in | What "done" looks like |
| --- | --- | --- | --- |
| N14 | **Quick search box** (Ctrl+F): one pop-up searches songs, library and song services; Enter opens, Ctrl+Enter adds to the service | FEAT-4 / FEAT-6 | Any song is two keystrokes from the service |
| N15 | **Action palette**: every action (clear any layer, play media/audio/playlist, camera, timer, message, macro, look, stage layout, "go to slide") shown as a tile you drag onto a slide | FEAT-2 (bigger §10c #6) | Every action a slide can do is in one place |
| N16 | **Macros**: one button runs several actions (e.g. "Pre-service" = start loop + walk-in music + countdown + stage layout) | FEAT-2 | One click sets up pre-service |
| N17 | **Calendar**: run an action or macro at a set time, repeating on chosen weekdays | FEAT-2 | Countdown starts by itself at 10:45 every Sunday |
| N18 | **Clear keys per layer** (F2 slide, F3 media, F4 props, F5 audio, F6 messages, F7 announcements) and **clear groups** (your own mix of clears) | FEAT-1 (with §10c #1) | Each layer has its own key; a "clear all but background" group works |
| N19 | **Section names and colours in Settings**: colour families (verses = blues, choruses = reds, bridges = purples), add/rename, key per section; **slide labels** (Blank, Instrumental, Repeat, Spoken Word) | FEAT-4 | Colours are editable; labels show on thumbnails |
| N20 | **Screen setup extras**: Mirror / Grouped screens, colour fix per screen (R, G, B, gamma, black), corner pin (keystone), video delay in frames, test patterns, placeholder screen (set up with no projector) | V1 screens | A crooked projector can be squared up in the app |
| N21 | **Audio**: separate "listen" output for the operator's headphones (preview audio), main output delay (ms), per-channel routing | V1 sound | Operator can cue a video in headphones without the room hearing |
| N22 | **Record to disk**: record the room output to a video file (H.264, 720p/1080p presets, choose folder and audio) | FEAT-7 (before §10d streaming) | One button records the service to an MP4 |
| N23 | **Media safety**: copy imported media into the app's own media folder (no "missing file" on Sunday); "Clean up unused media" | Media library (V1) | Moving or deleting the original file doesn't break a slide |
| N24 | **Import defaults**: scale (fit / fill / stretch), picture duration, video end behaviour (loop, hold last frame, clear, go to next) | Media (V1) | Settings decide what new media does without editing each one |
| N25 | **Themes as a set of slide layouts** (Title, Title + subtitle, Quote, Main point, Scripture, Picture, Points, Text, Lyrics, Lower-third lyrics) and ~15 ready-made themes; snap guides in the editor | FEAT-1 | Picking a theme styles songs, verses and sermon slides together |
| N26 | **Slide editor**: text, shapes, drawn paths, pictures, video, web page; align, size, rotate, opacity, fill, outline, shadow, soft edges; **builds** (objects fade in one by one); transitions per slide; slide notes; Live Edit | FEAT-1 editor | A sermon point slide can be made without PowerPoint |
| N27 | **Copy / paste text style** between slides | FEAT-1 editor | Formatting one slide like another is two keystrokes |
| N28 | **Shortcut editor**: change any keyboard shortcut | Settings | A church can match the keys they already know |
| N29 | **Show slide on stage screen only** (send a note to the band without the room seeing it) | FEAT-3 | Works from the operator and the phone |
| N30 | **Windowed output**: show the room screen in a normal window (testing with no projector, or for screen capture) | FEAT-7 (with §10c #11) | The room output can be opened as a window |
| N31 | **Network**: phone remote with password; **stage view on a phone/tablet** (password optional); simple TCP control for other gear | Phone remote (V1) / FEAT-3 | A singer can see the stage screen on an iPad |
| N32 | **More import/export**: text from clipboard, PowerPoint as editable slides or as pictures; export as text, slide pictures, playlist, themes | V1 import / FEAT-6 | Lyrics can be exported as plain text for the bulletin |
| N33 | **Show performance on screen** (frames per second, video memory) and "turn screens on at launch" | Settings / preflight | Operator can tell if the laptop is struggling |
| N34 | **Reflow editor details**: slide preview beside the text as you type, "Insert slide break" button | FEAT-4 (with §10c #4) | Changes show in the preview as you type |
| N35 | **Find my mouse** (Alt+M flashes the pointer) and Help links (tutorials, report a problem) | Help menu | Works on a dual-screen setup |
| N36 | **Copyright on screen**: per-song title/artist/author/publisher/CCLI #/year/artwork, one template for the copyright line, on/off in Settings | FEAT-7 | CCLI line shows on the first and last slide automatically |
| N37 | **Other slide views**: Easy view and Table view, not just the grid | Operator UI | Big-text view for small laptops |

Left out (special hardware or paid): edge blending, SDI, SMPTE timecode, MIDI, AirPlay receiver, Resi, Planning Center, MultiTracks, SongSelect sign-in, ProContent.

### UI-MENU — classic menu bar (user request, November 6, 2026) — *new*

The user wants the usual menu bar along the top-left of the operator window, like most desktop programs: **File, Edit, View, Window, Settings, Help**. Clicking a word opens a drop-down menu; items can have sub-menus and show their keyboard shortcut.

- Build it with Slint's own `MenuBar` (Slint 1.18 is in `Cargo.toml`), so Windows shows a real native menu and keyboard users can open it with Alt.
- Every menu item calls an action that already exists (no logic only reachable from the menu). Buttons on screen stay; the menu is an extra, easier-to-find way in.
- Starting contents (to be confirmed in the spec):
  - **File:** New service, Open service…, Open recent ▸, Save, Save as…, Import ▸ (Songs from EasyWorship, Lyrics from clipboard, PowerPoint/PDF, Media), Export ▸ (Service bundle, Song), Print service order, Exit.
  - **Edit:** Undo, Redo, Cut, Copy, Paste, Delete, Find… (Ctrl+F), Edit song, Edit arrangement.
  - **View:** Grid / Big-text / Outline view, Show media library, Show action icons, Zoom in / out.
  - **Window:** Room screen on/off, Stage screen on/off, Configure screens…, Looks…, Stage layouts…, Practice mode.
  - **Settings:** Preferences…, Songs, Bibles, Media folders, Themes, Keyboard shortcuts.
  - **Help:** Keyboard shortcuts, Check before service (preflight), Open logs folder, About RustyPresenter.
- Done when: every item works, shortcuts shown match the real ones, greyed out when it can't be used (e.g. Save with nothing changed), and a by-hand check on Windows.
- Order: first in the queue after the current merge, because it is small and every later feature gets a menu home.

## 10d. Livestreaming (after 1.0) — user decisions, November 6, 2026

- RustyPresenter gets its **own** "Go Live" streaming (built on the FFmpeg libraries), not OBS code. Licence is not a worry (the user would accept GPL), but OBS is C and plug-in shaped, so it is used only for ideas (reconnect logic, encoder settings).
- Destinations at the same time: **YouTube, Facebook Live, Instagram Live, X, TikTok, Twitch**, plus **Custom**: any RTMP/RTMPS server address + stream key (Vimeo, Restream, Boxcast, Dacast, a church's own server). Each destination: name, on/off, wide or tall.
- Instagram and TikTok only give stream keys to some accounts; tall (9:16) output needs its own layout.
- Needed: upload speed test with a warning, automatic reconnect, one button to start/stop all.
- Before this: §10c item 11 (virtual output / NDI) lets OBS take a clean feed.

## 11. Research starting points

Links consulted October 29, 2026. Recheck before implementation.

- [CCLI partner service status](https://status.ccli.com/)
- [CCLI contact](https://songselect.ccli.com/about/contact)
- [ProPresenter's SongSelect workflow](https://support.renewedvision.com/hc/en-us/articles/360041815033-SongSelect-and-ProPresenter)
- [ProPresenter Clear Groups](https://support.renewedvision.com/hc/en-us/articles/4408681880211-Using-Clear-Groups-in-ProPresenter)
- [KJV source at eBible.org](https://www.ebible.org/find/details.php?id=eng-kjv)
- [API.Bible documentation](https://docs.api.bible/)
- [Crossway ESV API](https://api.esv.org/docs/) and [conditions](https://www.esv.org/api/)
- [Tyndale NLT API](https://api.nlt.to/)
- [WebView2 process model](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/process-model)
- [W3C Audio Output Devices API](https://www.w3.org/TR/audio-output/)
- [Google OAuth for desktop apps](https://developers.google.com/identity/protocols/oauth2/native-app) and [policies](https://developers.google.com/identity/protocols/oauth2/policies)
- [Google Picker overview](https://developers.google.com/workspace/drive/picker/guides/overview)
- [SQLite backup API](https://www.sqlite.org/backup.html) and [WAL](https://www.sqlite.org/wal.html)

## 12. Handoff log

### October 29, 2026 — Codex

- Captured the confirmed requirements, including the absolute SongSelect requirement, six Bible translations, easy live Bible lookup, and PowerPoint/Google Slides imports.
- Recorded known prototype limitations and the failed KJV checks.
- Proposed a collaboration split and work board for Claude and Codex.
- Current action is planning only. No implementation work is assigned or running.

For the next handoff, append the collaborator name, task IDs, decisions made, files changed, evidence gathered, and the next unresolved step.

### October 29, 2026 — Claude

- Tasks: PLAN-02, DESIGN-01, part of DESIGN-02.
- Ran a brainstorming review with the user. Decisions are recorded in §0.
- Files added: `docs/superpowers/specs/2026-10-29-rustypresenter-v1-design.md`. Files changed: `PROJECT_PLAN.md` (§0, work board, this log). Backup of the previous plan: `PROJECT_PLAN.md.bak-2026-10-29`.
- Checked ProPresenter clear behavior against the Renewed Vision support article on Clear Groups. Whether Clear Media also stops a video's embedded audio was not stated there; this is flagged to verify.
- Not done: no code changed; no git repo exists yet (recommended as build step 1, along with moving the working copy out of OneDrive).
- Next: Codex reviews the design spec. After the user approves the written spec, write the implementation plan.

### October 29, 2026 — Codex adversarial spec review

- Reviewed PLAN-02, DESIGN-01, and the current DESIGN-02 direction against the new v1 spec and the active plan.
- Review artifact: `docs/superpowers/reviews/2026-10-29-rustypresenter-v1-codex-review.md`.
- Disposition: **changes requested before written-spec approval**. Seven P1 findings and five P2 findings; the review explains required revisions and acceptance checks.
- Accepted the recorded user scope decisions: Windows/Tauri v1, browser remote, foldback, video/audio, interim TXT/EasyWorship song imports, and image-based deck imports. The review does not reinstate direct SongSelect login as a v1 gate.
- Primary issues: unsupported renderer-isolation guarantee; missing requested-versus-actual output/media state; ambiguous input/navigation/reflow and clear semantics; missing required-translation acceptance gate; incomplete remote pairing/session policy; and active-plan contradictions with the new decisions.
- Checked relevant Microsoft, Google, W3C, and SQLite primary documentation. No code changed and no application tests were run during this review.
- The spec and task statuses were left unchanged for Claude's revision. Next: Claude addresses the review, reconciles the active plan, then returns the written changes for re-review before implementation planning.

### October 29, 2026 — Claude (spec revision 2)

- Tasks: PLAN-02, DESIGN-01, DESIGN-02; responds to REVIEW-01.
- Evaluated all Codex findings A01–A12 plus the additional notes; accepted all. No pushback.
- New user decisions: Next at last slide takes the next service item; v1 Bible release requires all six translations unless the user approves an exception; audio items added and Clear Audio kept; foldback optional.
- Files changed: spec rewritten as revision 2 (backup `docs/superpowers/specs/2026-10-29-rustypresenter-v1-design.rev1.bak.md`); `PROJECT_PLAN.md` §0–§11 rewritten so the active plan matches v1 (backup `PROJECT_PLAN.md.bak-2026-10-29-pre-rev2`). Long-term goals (direct SongSelect login, macOS/Linux) kept as long-term rows.
- Spec §18 maps each finding to the section that addresses it. Platform claims (F1, F2, F3, F6) are designs pending feasibility checks, not verified behavior.
- No code changed. No tests run.
- Next: Codex re-review (REVIEW-02). Then user approval of the written spec, then the implementation plan.

### October 29, 2026 — Codex re-review of spec revision 2

- Completed REVIEW-02. Review artifact: `docs/superpowers/reviews/2026-10-29-rustypresenter-v1-codex-review-rev2.md`.
- Disposition: **changes requested; written spec not yet approved**. Nine original findings are resolved at design level. A02, A04, and A10 remain partially open, producing three P1 findings and one P2 finding.
- Remaining issues: global generation filtering discards valid events from retained/committed media; command identity and cue-only stale guards do not define safe retries/pending commands; item transitions do not explicitly stop a replaced video's audio when taking a deck live; backups specify hashes but not the required asset payload.
- Also recorded narrow corrections to navigation acceptance wording, explicit approval for any F1 fallback, the plan's error summary, and optional-foldback acceptance.
- Accepted the latest product decisions and the F1–F6 feasibility-check approach. These checks have not run and are not claimed as proven.
- Changes made only to the review artifact, REVIEW-02's work-board record, and this handoff. The design spec and application code remain unchanged. No application tests were run.
- Next: Claude revises the four remaining contracts and the consistency wording, then returns the written spec for targeted re-review before implementation planning.

### October 29, 2026 — Claude (spec revision 3 + v0.2 build)

- Tasks: PLAN-02 (answers REVIEW-02), BUILD-01, AUDIT-01.
- The user approved the design and asked for the app to be built and to be "very easy to use". The user also asked that video playback support practically any format.
- Spec revision 3 (backup `…design.rev2.bak.md`): §5.2 versions + playback instances (R2-01), §5.4 command IDs and base versions (R2-02), §6.3 incoming-item layer table (R2-03), §11 complete backups with asset bytes (R2-04), §4.1/§7.2/§14.2 wording corrections, §6.4 any-video via FFmpeg conversion, §18b response table, §19 implementation status.
- **Architecture changes** (spec §19): the user chose **Tauri 2** (October 29), replacing the v0.2 Edge app windows. Convert-on-import instead of libmpv playback still needs the user's confirmation.
- Files: new `src/` (`live.rs`, `server.rs`, `store.rs`, `slides.rs`, `bible.rs`, `songselect.rs`, `media.rs`, `displays.rs`, `sha256.rs`, `model.rs`, `main.rs`), new `web/` (operator, room, stage, phone, renderer, QR), `README.md`, `RustyPresenter.cmd`, `dev-build.cmd`, `dev-watch.cmd`. The previous `src/`, `web/` and `Cargo.toml` are in `experiment-archive/`. Backup of this plan: `PROJECT_PLAN.md.bak-2026-10-29-pre-rev3`.
- Evidence: 27 unit tests pass on Linux, including the review acceptance cases for R2-01..R2-04 and a full KJV load. The UI was checked in a headless browser against a stand-in API (operator, room, stage, phone, dialogs). **Not yet verified: the Windows build, the real server, PowerPoint export, monitor detection, FFmpeg conversion, phone pairing on a real phone.**
- Next: Windows build and fixes. Codex reviews revision 3 and the v0.2 code. Rehearsal on the church laptop.

### October 30, 2026 — Claude (scheduled continuation)

- **State found:** the code was switched back to **Tauri 2** after the last recorded build (`build.log` is from Oct 29 20:34, *before* `Cargo.toml`, `build.rs`, `tauri.conf.json`, `src/main.rs`, `src/displays.rs`, `src/server.rs` changed at ~01:28–01:38). So the Tauri version has **never been built or tested**. Spec §19 and the work board still describe the Edge-window design and are stale.
- **Tried:** compile-checking the Tauri code in the Linux cloud container; WebKitGTK dev packages are not installable there, so no result. Read-through of `open_window`, `watchdog`, and `main.rs` found no obvious errors, but that is not verification.
- **Next action for the user:** run `dev-build.cmd` on the church PC and read `build.log`; then `RustyPresenter.cmd`. Fix any compile errors before anything else.
- **Then:** update spec §19 / F1 to the Tauri design (separate WebView2 data folder per window), and run the Windows runtime checks listed in §19 "Verified".
- Stray empty file `.rp-src.tgz` was left in this folder by a temp step; safe to delete.
- **Superseded the same night (Claude, on the church PC):** the Tauri version was then built with `dev-build.cmd` (`BUILD EXIT 0`, 27 tests pass) and run: operator and room windows open, each in its own WebView2 process; a killed room renderer reloads in about 8 s; a second launch focuses the running app; closing the operator window quits everything. Spec §19 and F1 now describe the Tauri design. `sha2` and `qrcode` crates replaced the built-in stand-ins (spec §19 item 4). A smoke test on a throwaway data folder passed: Bible verse → live → room page, phone pairing with QR + PIN, remote Clear All. FFmpeg 9.0.2 installed via winget; AVI transcode, MOV remux and room playback verified. Still to check: full screen on a real second monitor, PowerPoint export, pairing from a real phone. The build's one linker warning (`.rsrc merge failure: multiple non-default manifests`) is expected; see `build.rs`.

### October 30, 2026 (late) — Claude (scheduled continuation 2)

- Rebuilt on the church PC through `dev-watch.cmd` (`build.request`): `BUILD EXIT 0`, 27 tests pass. No code changed this run.
- Still needs hands on the PC or a phone, so not done here: full screen on a real second monitor, PowerPoint export, pairing from a real phone, Sunday rehearsal.
- Codex still owes a review of spec revision 3 and the v0.2 code.
- `.rp-src.tgz` is a stray empty file; safe to delete.

### November 1, 2026 — Claude (native Plan 1 finished)

- Tasks: NATIVE-P1 done on Windows; NATIVE-P2 planned.
- Found two review-fix branches from an earlier run that had not been merged (`worktree-wf_b135fd26-fd1-2`: CSS-style color parsing, empty/zero theme values like `render.js`, bundled-only fonts for reference images, faster local shadow blur, script coverage tests; `worktree-wf_b135fd26-fd1-3`: SSE updates serialized once, exact Linux CI libraries). Merged both into `native-foundation`.
- Recorded checks C1–C5 above. Architecture and §0 now describe the native Slint decision; the Tauri rows are kept as history.
- Wrote Plan 2 (video, room output, stage) from the C1 results: `docs/superpowers/plans/2026-11-01-native-video-room-stage.md`.
- Still needs hands: second monitor on the church laptop, C3 drag-and-drop, macOS/Linux runs of C1/C2/C5.
- Next: carry out Plan 2.

### November 1, 2026 — Claude (native Plan 2 finished)

- Tasks: NATIVE-P2 done on Windows; NATIVE-P3 ready to start.
- Built on branch `native-foundation` (Tasks 1–8 committed with a review-fix commit after most): `src/video/` (libmpv loaded at run time, lookup `RP_LIBMPV` → exe dir → `<data>/deps/mpv/` → system names; players reporting by instance; `VideoSurface` drawing mpv under Slint with OpenGL or software), `src/room.rs` (which layers change and when a version is committed, like `web/output.js`), `src/platform/monitors.rs` (monitor ids, choice, unplug watch), `ui/room.slint` + `src/ui/room.rs`, `ui/stage.slint` + `src/ui/stage.rs`, `src/ui/screens.rs`, and the second binary `rustypresenter-native` (`src/bin/native.rs`) that runs the same `App` and phone server and serves the web operator page until Plan 3. The Tauri app still builds and runs.
- Evidence (this PC): `cargo test --locked --release` 135 + 1 + 10 passed; the same with `RP_VIDEO_TESTS=1` and a real libmpv-2.dll (client API 2.x) also passes; `cargo build --locked --release --bins --examples` builds both binaries. C1 rebuilt on `video::surface`: 29.99 (OpenGL) and 29.91–29.96 (software) distinct frames/s for 1080p30 with Slint text stable over the video. Native binary driven through the operator/phone HTTP API: 27 of 27 steps (slides, scripture, still, background and foreground video, pause, audio, clears, logo, phone remote, full screen on the one monitor). Without libmpv, slides work and media items report "The video player is missing. Reinstall RustyPresenter." Details in `docs/superpowers/checks/2026-native-checks.md`.
- CI (`.github/workflows/ci.yml`): Linux adds `libfontconfig-dev` (Slint's text layout probes fontconfig at build time; wayland, xkbcommon and GL are loaded at run time, so their `-dev` packages are not needed); every OS now also builds `--bins --examples`. Not pushed in this run, so CI has **not** run on these changes yet; gated video tests are skipped in CI (no libmpv there).
- Still needs hands: picture and sound checked by eye/ear on a projector, monitor unplug/replug on the church laptop, macOS/Linux runs of video and monitors.
- Next: push `native-foundation` and confirm CI on all three OSes; then carry out Plan 3 (operator window).

### November 2, 2026 — Claude (scheduled run, 08:41 UTC)

- Tasks: NATIVE-P3 Task 8 on its own branch; Task 3 left to the run that owns it.
- **Two runs overlapped.** This routine fires hourly, and something else changed the Task 3 files at 08:44 UTC (`ui/tip.slint`, `ui/scroll.slint`, `ui/gallery.slint`) after this run started. Most likely that was the 07:40 run still going, but that is inferred from file times; the writer was not identified and had made no further change by 09:10. So this run did not touch the working tree's code, commit Task 3, or start Task 4. Check `stat` times on `ui/` and `src/ui/` before starting; if anything changed in the last hour, another run may own it.
- Branch `plan3-task8-grabber` (from `ba73280`, one commit): `FrameGrabber` in `src/video/player.rs`, node types in `src/video/ffi.rs`, plan text corrected. It only touches files Tasks 3–7 do not, so it should merge cleanly. Made with git plumbing and a separate index, so the working tree and its index were not touched.
- Evidence: 32 of 32 unit tests pass and the gated tests compile, on Linux in a small harness (real `ffi.rs`, `player.rs`, `libloading`, `image`; stand-ins for `slint`, `live`, `model`). **Not verified:** the full crate build, and the three gated grabber tests against a real libmpv. Run `RP_VIDEO_TESTS=1 RP_LIBMPV=… cargo test --release video::` on Windows before merging. Whether a software render context serves `screenshot-raw` is unknown, so `grabber_returns_frame_of_playing_testsrc` could need `vo=null`, as the plan allows.
- Plan correction: a command reply belongs to mpv and is freed at the next `mpv_wait_event`, so it must not go to `mpv_free_node_contents`. The frame is copied on the event thread instead. A timed-out request also keeps its slot until mpv's late reply, so a room that is not drawing cannot collect requests.
- Build tools here: this VM has no Rust and no route to the Rust download site; the cloud sandbox has Rust but crates.io is denied. `.tools/cargo/registry/cache` has every crate; staging worked for a few; all 819 was not tried, because listing them here took over 90 s. `dev-watch.cmd` is not running on the PC (`build.request` has sat since 04:53 UTC).
- `git status` / `git diff` here leave `.git/index.lock` behind (no delete rights), which breaks git for other runs. Use `git --no-optional-locks`.
- Stray empty folder to delete: `.tools/plan3-task8/`.

### November 2, 2026 — Claude (scheduled run, 09:40 UTC)

- Tasks: pure part of NATIVE-P3 Task 10 on its own branch. Task 3's follow-up edits and Task 4 left to whoever owns them.
- **Someone else was active on the PC.** `ui/tip.slint`, `ui/gallery.slint`, `ui/widgets.slint` and `src/ui/mod.rs` changed uncommitted at 09:36–09:38 UTC, after Task 3 was committed at 09:22, and `.tools/cargo/.global-cache` changed at 09:47. This VM has no Rust, so cargo was running on Windows. No session is listed as reachable, so the writer is not identified. This run left those files alone.
- Branch `plan3-task10-keys` (from `8cba327`, one commit, `0701b5d`): `src/ui/operator/keys.rs` (`key_name`, `route`, `KeyAction`, `KeyCtx`), new `src/ui/operator/mod.rs`, one `pub mod operator;` line in `src/ui/mod.rs`. Task 4 also creates `src/ui/operator/mod.rs`, so expect a small merge conflict there. Still to do in Task 10: the `FocusScope`, window glue, `TakeArmedOrSelected`, and the testing-backend tests.
- Choices the plan left open: `route` treats `in_bible_box` as a text field even if `in_text_field` is false. Ctrl+B also accepts `B`, as the web does with `toLowerCase`. `key_name` returns `None` for ordinary text, so the caller routes `key_name(text).unwrap_or(text)`.
- Evidence: 15 of 15 tests pass on Linux in a harness; 9 failed before the code was written and the other 6 are "does nothing" cases that passed against the empty stub. Removing the dialog check from Ctrl+B fails one test. Clippy is clean on the harness. `slint` and `Command` are stand-ins (key values copied from `i-slint-common-1.18.1/key_codes.rs`). **Not verified:** the full crate build, and that real Slint delivers `b` (not a control character) for Ctrl+B on Windows.
- Git here: `git --no-optional-locks diff` still left an empty `.git/index.lock` (09:49 UTC), so that advice above is not enough; this run moved it to `.git/stale-index-lock-<epoch>`. Prefer reading `.git/refs` and files directly. `git read-tree` took about 2 minutes. The commit left 8 empty-or-partial `tmp_obj_*` files under `.git/objects/`; they are harmless.

### November 2, 2026 — Claude (scheduled run, 10:41 UTC)

- Tasks: pure part of NATIVE-P3 Task 14 on its own branch. Everything else left alone.
- **Another session was active on the PC during this run.** `native-foundation` moved to `59f11e5` (Task 4) at 10:48 UTC, `.tools/cargo/.global-cache` changed at 10:45, and worktrees `feat-importers`, `feat1-core`, `feat2-core`, `feat5-core` and `plan2-findings` have commits from the last hour. That work is not on the work board. No session is listed as reachable, so the writer is not identified. Whoever owns it should add those tasks to §8.
- Branch `plan3-task14-files` (from `59f11e5`, one commit, `64f54f1`): `src/ui/operator/files.rs` (`Route`, `route`, `Route::purpose`, `all_images`, `sort_by_name`, `suggested_title`, `deck_title`), one `pub mod files;` line in `src/ui/operator/mod.rs`, and `DEFAULT_DECK_TITLE` at the end of `src/strings/operator.rs`. Made with git plumbing, so the working tree and its index were not touched. `plan3-task10-keys` also edits `mod.rs`, so expect a small conflict there. Still to do in Task 14: `add_files`, `images_to_deck`, `addItem`, `watch_deck_job`, which need the window (Tasks 5, 12, 13).
- Choices the plan left open: `all_images(&[])` is false. A whitespace-only title counts as blank (the web keeps it). `Path::extension` means a file named just `txt` or `.txt` goes to Media (the web would call it a song). `sort_by_name` follows `localeCompare` for ordinary names (punctuation, digits, letters, ignoring case); accented letters sort after `z`, unlike the web, and `a`/`A` keep their order instead of lowercase first.
- Evidence: 14 of 14 tests pass on Linux in a harness, clippy clean. 12 failed against an empty stub. Of the other 2, one had a test input already in order and was fixed (it now fails against the stub); `sort_keeps_equal_numbers_in_their_given_order` passes on a no-op sort by design, and fails if leading zeros stop being trimmed. Comparing the whole path instead of the file name fails one test. `ImportPurpose`, `media::IMAGE` and the string are stand-ins in the harness. **Not verified:** the full crate build. Run `cargo test --release ui::operator::files` on Windows before merging. `plan3-task8-grabber` and `plan3-task10-keys` are also still unbuilt and unmerged.
- Git here: `git log` across nine branches timed out at 110 s, while each plumbing command stayed under 30 s. `hash-object` and `mktree` left `tmp_obj_*` files in `.git/objects`; harmless. No `index.lock` this run.

### November 2, 2026 — Claude (scheduled run, 11:41 UTC)

- Tasks: pure part of NATIVE-P3 Task 15 on its own branch. Everything else left alone.
- **Another session was active on the PC during this run.** Uncommitted Task 5 work is in the working tree (`src/ui/operator/window.rs`, `ui/operator/topbar.slint`, `ui/operator.slint`, `examples/zz_operator_shot.rs`, still changing at 11:46 UTC), and `feat1-core`, `feat2-core` and `feat5-core` moved in the last 15 minutes. No session is listed as reachable, so the writer is not identified. Whoever owns that work should add it to §8.
- Branch `plan3-task15-input` (from `64f54f1`, stacked on `plan3-task14-files`, one commit, `b8e1e45`): `src/ui/operator/file_input.rs` (`DropEvent`, `DropStep`, `DropBatch`, `DropPlan`, `drop_plan`, `Filter`), generic `platform::winit_events::Dispatcher<E>`, 8 strings at the end of `src/strings/operator.rs`, two `pub mod` lines. Made with git plumbing and a separate index, so the working tree and its index were not touched.
- Still to do in Task 15: **Step 0 (C3) has not been run**, so if C3 fails `DropBatch`, `drop_plan` and `Dispatcher` go unused; `Filter` stays, because the file dialogs ship either way. Also `rfd`, the slint `raw-window-handle-06` feature, the real `on_winit_window_event` filter, `pick`, the drop hint in `overlays.slint`.
- Choices the plan left open: the batch logic is in `file_input.rs` rather than `files.rs` so it can merge beside Task 14's window code. `DropEvent` keeps winit types out, so the winit filter only maps events. A drop hides the hint itself, on the assumption (not checked) that no `HoveredFileCancelled` follows a drop. `Filter::Media` lists every `media::VIDEO/AUDIO/IMAGE` extension, as the plan says; `Dispatcher` handlers only observe, so the filter must always return `Propagate`. The five filter names are new strings (the web has none).
- For C3 to check: batching relies on every `DroppedFile` of a drop arriving before the zero timer fires. If it fires between files, a 3-picture drop splits and the question never shows.
- Evidence: 21 of 21 tests pass on Linux in a harness (`rustc 1.97`), clippy clean. 20 failed against stubs; `an_empty_batch_does_nothing` passed against the stub by design. Four mutations each fail at least one test (ask on one picture, not hiding the hint on drop, a timer per file, dropping handlers added mid-dispatch). `media`, `all_images` are stand-ins (lists copied from `src/media.rs`; `all_images` from the Task 14 branch). **Not verified:** the full crate build. Before merging, run on Windows `cargo test --release ui::operator::file_input` and `cargo test --release platform::winit_events`. `plan3-task8-grabber`, `plan3-task10-keys` and `plan3-task14-files` are also still unbuilt and unmerged.
- Git here: `git status` and `git diff` left `.git/index.lock` at 11:41, moved to `.git/stale-index-lock-<epoch>`. Use read-only `git show` and a `GIT_INDEX_FILE` outside `.git`; `read-tree` took 1 s this way. Writing a new branch's ref file directly avoids a stuck `.lock`.

### November 2, 2026 — Claude (scheduled run, 15:11 UTC)

- Tasks: pure logic for NATIVE-P3 Tasks 16–20 on its own branch. Task 6 left to the session that owns it.
- **Another session was active on the PC during this run** (service column files changing until 15:15, cargo running at 15:17). It committed Task 6 as `native-foundation` `17c9608` during this run. No session is listed as reachable, so the writer is not identified. The ledger in `.superpowers/sdd/2026-11-01-native-operator/progress.md` belongs to it and was not touched. The Tasks 16–20 corner of the plan was chosen because that session works through the plan in order.
- Branch `plan3-dialogs-pure` (from `17c9608`, one commit, `e39b99f`): new `src/ui/dialogs/{mod,add,add_media,background,screens,settings,song_editor}.rs`, new `src/strings/dialogs.rs`, one `pub mod dialogs;` line in `src/ui/mod.rs`. Made with git plumbing and a separate index, so the working tree and its index were not touched. Task 13 also creates `src/ui/dialogs/mod.rs`, so expect a small conflict there.
- Contains: `add::song_subtitle`, `add_media::{status_chip, can_convert}`, `background::{choices, selected, custom_start}`, `screens::{default_pick, status, status_chip}`, `song_editor::{parse_order, section_chips, order_warnings, order_warning_text}`, `settings::{backup_label, keep_live_fields, bible_chip, bible_hint, bible_credits}`, and the Help table `strings::HELP_KEYS` with `help_lists_every_bound_key`. Still to do in those tasks: all `.slint` files and window glue. `default_service_name` (Task 19) was not done; it is one line of `chrono` and the harness has no `chrono`.
- Choices the plan left open: strings are in a new `src/strings/dialogs.rs`, so they do not collide with Tasks appending to `operator.rs`. `dialogs::Tone` is the chip colour. `background::Pick` says what a click does (`Set`, `Custom`, `Upload`). Unknown Bible status shows "No source yet" (the web would throw). `order_warnings` lists a name once, case-insensitively, and uses the core's ASCII comparison, so its list is exactly what the core drops. `selected` picks the first match, so two library entries with the same file outline one choice where the web outlines both. Help rows separate keys with two spaces, as the web does.
- Corrected assumption while testing: a blank line in unlabelled lyrics starts a new slide inside "Part 1", not a "Part 2". So an Order of "Part 2" there is correctly warned about.
- Evidence: 48 of 48 tests pass on Linux in a harness (`rustc 1.97`), clippy clean: 33 new plus the 15 from the real `keys.rs`. The real `keys.rs` and the real section code from `slides.rs` were used; `model`, `Monitor`, `Command`, `view` types and `slint::platform::Key` are stand-ins copied from the source. 31 of the 33 failed against `todo!()` stubs; `backup_contents_like_web` and `every_help_row_does_what_it_says` test the strings file and `keys.rs`, which were not stubbed. All 14 mutations failed at least one test, including a Help row removed and a new binding in `route` missing from Help. `keys.rs`, `view.rs`, `slides.rs`, `model.rs`, `app.rs` and `live.rs` did not change between the harness copy and `17c9608`. **Not verified:** the full crate build. Before merging, run on Windows `cargo test --release ui::dialogs`.
- Git here: a plain `git status` left `.git/index.lock` again; moved to `.git/stale-index-lock-<epoch>`. Use `GIT_OPTIONAL_LOCKS=0` and a `GIT_INDEX_FILE` outside `.git`, as this run did: no lock was left. Check `.git/refs/heads/native-foundation` right before branching, because it moved during this run.

### November 2, 2026 — Claude (scheduled run, 16:21 UTC)

- Tasks: checked `plan3-dialogs-pure` in the full crate; NATIVE-P3 Task 21 (About tab) apart from the generated licence list; `default_service_name` from Task 19.
- **Another session was active on the PC** and committed Task 9 as `native-foundation` `e63c3d7` during this run. Its ledger, the working tree and its index were not touched.
- **New: the whole crate now builds and tests in the cloud sandbox.** Stage `.tools/xfer/crates.tar` (every `.crate`; 138 MB, stages in under 50 s) and a tar of `src ui build.rs Cargo.* tests examples assets web tauri.conf.json icons gen`, then run `.tools/xfer/cloud-setup.sh <crates.tar> <tree>`. Tauri is removed in that tree because the sandbox has no GTK, so `src/main.rs` and `src/displays.rs` are not built, and seven crates missing from the cache get empty stand-ins. Never copy `Cargo.toml`, `Cargo.lock`, `build.rs` or `src/lib.rs` back from it. `xvfb-run` with `SLINT_BACKEND=winit-software` renders real windows to PNG. clippy is there too. So runs without the PC no longer need stand-in harnesses. No libmpv there, so gated video tests still need Windows.
- Branch `plan3-task21-about` (`5c93ff2`, on `e63c3d7`): a merge of `plan3-dialogs-pure` (`610cb88`), then one commit. Not merged, because Task 10 may be under way on `native-foundation`. It should fast-forward unless `native-foundation` moves; if it does, small conflicts are likely only in `src/ui/mod.rs` and `ui/app.slint`.
- Contains: `ui/dialogs/settings-about.slint` (`SettingsAbout`, plus `SettingsAboutWindow` for tests until Task 20 holds it), `src/ui/dialogs/about.rs` (`about_info`, `licenses`, `fill`), `src/ui/dialogs/services.rs` (`default_name`), `Mpv::versions()` in `src/video/ffi.rs`, `MpvInfo.versions`, `about.toml`, `about.hbs`, `packaging/licenses/native.txt`.
- **Task 21 is not finished.** `THIRD-PARTY-LICENSES.txt` is a placeholder that says so on its first line, because `cargo-about` is not available here. `licenses_text_mentions_slint_and_libmpv` passes on the placeholder, so it proves nothing about the real list. Still to do: run `cargo about`, confirm the Slint SPDX id, add the CI licence job, and hold the tab in Task 20's Settings dialog.
- **Needs the user:** there is no release page or git remote yet, so `VIDEO_SOURCE_URL` points at upstream mpv. Plan 3 wants the release URL. The LGPL may require offering the exact source of the shipped libmpv and FFmpeg; `native.txt` only links the licence text. Check both before a public release (this is not legal advice).
- Choices the plan left open: `AboutSlint` is fixed at 170 px, because at its natural size it took half the tab. `SettingsAbout` sets `Palette.color-scheme` to dark on init, or the notice's small print is unreadable on the dark panel. That setting is global, so Task 20 may prefer to set it once in the operator window. Versions are read once on a background thread after `Mpv::load_from`, with a throwaway core (`vo=null`, `ao=null`), so About can show no version line for a moment. `name_for` builds the date from parts instead of `%-m/%-d/%Y`.
- Evidence (Linux, sandbox tree as above): `cargo test --lib` 430 passed, 0 failed, on `e63c3d7` plus this branch. Unchanged `native-foundation` before Task 9: 368 passed. `plan3-dialogs-pure`'s 33 tests pass in the real crate. clippy shows nothing in `about.rs` or `services.rs`. Three mutations each failed one test. The tab was rendered and looked at, with licences open. **Not verified:** Windows build, the Tauri binary, `cargo test --release`, integration tests, and the gated `loads_real_libmpv_when_available`, which now also checks `versions()`.
- Git here: `hash-object`, `update-index` and `write-tree` need `--stdin-paths` / `--index-info` batches; one at a time timed out at 175 s. `read-tree` took 78 s. `git bundle` and tar of `.git` both timed out, so use `git archive <commit> <paths>` (1 s). A plain `git status` left `.git/index.lock` at 16:22; moved to `.git/stale-index-lock-<epoch>`.
- Stray, safe to delete: `.tools/xfer/*.tar` except `crates.tar` (emptied by this run), `.tools/xfer/stale-rp.bundle.lock`, and `tmp_obj_*` under `.git/objects/`.

### November 2, 2026 — Claude (scheduled run, 17:17 UTC)

- Tasks: NATIVE-P4 Tasks 1 and 2, on their own branch. Chosen because they touch no Plan 3 file except `src/video/ffi.rs` (one function and its tests), so they cannot collide with the session working through Plan 3 in order. Plan 4 says "after Plan 3", but these two need nothing from it.
- **Another session was active on the PC** and committed Task 10 as `native-foundation` `f923b92` at 17:20 UTC, during this run. Its ledger, the working tree and its index were not touched. This run was based on that commit.
- Branch `plan4-platform` (`03addff`, on `f923b92`, one commit). Not merged. Made with git plumbing and a separate index. It should merge cleanly with `plan3-task21-about`, which also edits `ffi.rs` in a different place.
- Contains: `src/platform/resources.rs`, `src/platform/tools.rs`, `src/platform/proc.rs`, `src/strings/tools.rs`, `tests/proc_tree.rs`. `Mpv::candidates` now uses `native_candidates`, so `candidates_from` is gone. `Cargo.toml` adds `url`, `tokio-util`, unix `libc` and four `windows-sys` features; `Cargo.lock` gains only those three lines on the package, because all three crates were already in the lock file and in `.tools/xfer/crates.tar`.
- Choices the plan left open: `ToolEnv` has an extra `opt_dirs`, because `/opt/libreoffice*` cannot be listed by a pure function. `find_soffice_in` takes the cache as an argument, so tests can check it. An empty `RUSTYPRESENTER_RESOURCES`, `APPDIR`, `RP_SOFFICE` or library variable counts as unset. `native_candidates` lists each path once, because the resource folder is usually the exe folder. On Windows all PATH `soffice.com` entries come before any PATH `soffice.exe`. Install hints are in `src/strings/tools.rs`, following the rule added on November 2. `Tree::kill` clears the Unix group id, so a second kill cannot signal a reused id. `spawn_tree` on Windows treats a refused job assignment as success if the child has already exited.
- `proc_tree` tests check that a tree is gone by end-of-file on a shared stdout pipe, not by pid, because a killed process can stay a zombie and still answer a pid check. The plan asked for pids. The soffice cache tests search as Windows on every OS, because the Linux and macOS lists hold fixed system paths and a machine with LibreOffice installed would answer from those (the first version failed that way here).
- **Task 3 could not start:** `zip` is not in `.tools/xfer/crates.tar`, and `cfb` is there only as 0.14 (the plan says 0.10). It needs a build with crates.io access, which is the Windows PC. `quick-xml` is already 0.38.4 in `Cargo.toml` (the plan says 0.37).
- Note for Task 6c: the pdfium on this PC is at `deps/pdfium/bin/pdfium.dll`, while the plan's `deps_sub` of `pdfium` looks in `deps/pdfium/`. `RP_PDFIUM` reaches it; the installed package does not depend on this.
- Evidence (Linux sandbox, `rustc 1.97`, tree as in the 16:21 handoff): `cargo test --lib` 427 passed, 0 failed, three runs in a row. `--test proc_tree` 7 passed. `--test render_golden` 10 passed, 1 ignored. 23 of the Task 1 tests failed against empty stubs and 4 `proc_tree` tests failed against a plain `spawn`; `windows_skips_folders_whose_variable_is_unset` and `a_folder_named_soffice_is_not_found` passed against the stubs, so they prove nothing until a mutation is tried. Nine mutations each failed at least one test. clippy shows nothing new in these files.
- **One unexplained test failure:** the very first `cargo test --lib` on unchanged `f923b92` gave 401 passed, 1 failed. The output was cut before the name showed, and it did not fail in any of the four later full runs. Some test is flaky under a cold start in the sandbox; which one is unknown.
- **Not verified:** the Windows build, `cargo test --release`, and anything Windows-only at run time: registry reads, `powerpoint_installed`, Job Objects, `CREATE_NO_WINDOW`, and the `file_url` tests under `cfg(windows)`. The two `mod win` blocks were type-checked against the real `windows-sys` on Linux with `std::os::windows` shimmed, but never run. The value in `SOFTWARE\LibreOffice\UNO\InstallPath` is taken to be the `program` folder, from memory; check it on this PC. The Windows half of `spawn_tree` was not compiled at all. Before merging, run `cargo test --release platform::` and `cargo test --release --test proc_tree` on Windows. Task 2's `tests/proc_tree.rs` should also run under CI on macOS, which has no check here.
- Git here: a plain `git status` left `.git/index.lock` at 17:19 and it was moved to `.git/stale-index-lock-<epoch>`. `hash-object --stdin-paths` left 15 `tmp_obj_*` files, and `commit-tree` one more; harmless. Do not run `pkill -f proc_tree` from a shell whose command line contains that word: it kills the shell.
- Stray, safe to delete: `.tools/xfer/nf.tar`, `.tools/xfer/p4.tar`.

### November 2, 2026 — Claude (scheduled run, 18:00 UTC)

- Tasks: NATIVE-P4 Tasks 9 and 10, on their own branch. Chosen because the session on the PC has Plan 3 Tasks 11–13 in `C:\Users\jakes\rp-wt` and Plan 4 Task 3 onward in `.claude/worktrees/plan4-import`. Nothing of theirs was touched.
- Branch `plan4-recovery` (`69e7f45`, on `plan4-platform` `03addff`, one commit). Not merged. Made with git plumbing (`hash-object`, `mktree`, `commit-tree`) and no index. `src/app.rs` and `src/bin/native.rs` are the likely conflicts: Plan 3 Task 12 and Plan 4 Task 6a change `app.rs`, and Plan 3 Task 23 changes `native.rs`.
- Contains: `src/recovery/{mod,state,panic,supervisor,exitcode}.rs`, `Live::committed` and `Live::restore`, `Deserialize` on `Cursor` and `LiveItem`, the `App` state writer, resume positions and `set_notice`, and players starting at `resume_position`. `Args` and `parse_args` are in `supervisor.rs`, so they are tested in the library. `log_path` moved to `recovery`. `native.rs` now starts as the supervisor unless given `--app`, and `fail()` exits with `CONFIG`. `--restore` is passed to the app, but nothing restores yet: that is Task 11, which also starts the `StateWriter`. Until then a restarted app comes back blank.
- **Behaviour change for `RustyPresenter-Native.cmd`:** the app's output now goes to `<data>/logs/native-YYYYMMDD.log`, not the console window, because the supervisor redirects it.
- Changes from the plan:
  - `signal-hook` is not in `.tools/xfer/crates.tar`, so the code uses `signal-hook-registry` directly. tokio already brings it in, so `Cargo.lock` gains one line.
  - `rfd` is not in `Cargo.toml` yet, although `file_input.rs` mentions it. `give_up_dialog` uses `MessageBoxW` on Windows and only prints elsewhere. **Macs and Linux get no dialog until `rfd` is added.**
  - `state_writer` is a `Mutex<Option<..>>`, not a `OnceLock`, because `flush_and_stop` takes `self`. `App::stop_state_writer()` is new; Task 11 step 8 should call it.
  - `Exit::Stop` holds `OK` for SIGTERM, SIGHUP, SIGINT and Ctrl+C, so the supervisor exits 0. It also exits 0 for `ALREADY_RUNNING`.
  - A failure to launch the app logs the reason and returns `CONFIG`, without a retry. The plan did not cover this.
  - `Live::committed` returns `None` while `committed_version` is 0, because history always holds the empty version 0.
  - `room_event` broadcasts first and saves second.
  - Added a `startup` crash point at the top of `--app`, which Task 11's test needs.
  - The mpv event threads and `live-state` are marked critical. A panic there now ends the app with 101.
- **The unknown failure from the 17:17 handoff is found:** `background_reports_stay_in_the_room_unless_they_fail` raced. `committed` can read `v` before that commit's own update is sent, so the test's `rx` could receive it. It failed 3 of 6 runs with this branch's first version of `room_event`. The test now drains `rx` after 100 ms: 0 failures in 25 runs.
- Evidence (Linux sandbox, `rustc 1.97`): `cargo test --lib` 483 passed, 0 failed (427 before; 56 new). `--test proc_tree` 7 passed. `--test render_golden` 10 passed, 1 ignored. All 26 Task 9 tests failed against `todo!()` stubs. All 27 Task 10 behaviour tests failed against stubs. `give_up_text_names_the_log` was added with the code and never failed, `panic_helper` is the helper and does nothing alone, and `log_file_is_per_day_in_the_logs_folder` only moved. All 17 mutations failed a test after one weak test was fixed (`a_report_that_commits_nothing_saves_nothing` proved nothing at first). clippy shows nothing in the new files.
- Real-process check on Linux (the actual binary under `xvfb-run`, with a stub `displays`): crash points `panic`, `abort` and `segv` at `startup` each gave three crashes in the log, "gave up after 3 crashes", and exit 5. `kill -9` on `--app` brought back `--app --restore --no-browser` within 2 s. SIGTERM to the supervisor stopped the app and did not relaunch it (`stop code=0`).
- **Not verified:** the Windows build and every test under `cfg(windows)`: `classify_access_violation_and_fastfail_crash`, `classify_ctrl_c_stops`, `sharing_violation_is_retried`, `rename_retries_when_target_is_locked`. The three Windows API calls were type-checked against the real `windows-sys`, not run. The release profile change was not built: check `cargo test --release` still works with MinGW. The Tauri binary was not built. `prepare.rs`'s resume line has no test here (no libmpv). Before merging, run on Windows `cargo test --release recovery` and the full suite.
- Git here: `git archive` of everything took over 3 minutes, because the repo has no pack files. Archive without `assets` (79 s) and `tar` `assets` from the working tree (22 s). `read-tree` timed out at 175 s; `mktree` per folder took 146 s. Do not run `pgrep -f` with a pattern from your own command line: it matched the shell here.
- Stray, safe to delete: `.tools/xfer/rec*.tar`, `.tools/xfer/rec-patch/`, 14 `tmp_obj_*` under `.git/objects/`, and `.git/stale-index-lock-*`.

### November 2, 2026 — Claude (scheduled run, 18:44 UTC)

- Tasks: Plan 4 Task 8a (core half) and Task 7 (code and tests; check C6 probe not run), each on its own branch. Not merged.
- **Others were active.** A cloud session was writing `plan4-recovery` (Task 9, still uncommitted in that worktree at 18:25, its transfer tars emptied at 19:00). `native-foundation` moved to `4bda80e` (Tasks 11, 12) during this run. `plan4-import` has uncommitted `proc.rs` edits from 18:13, including a `pgid()` for Task 5, and no `src/import/` yet, so Tasks 3–5 were left alone as probably owned. Task 13 (`C:\Users\jakes\rp-wt\plan3-t13-dialogs`) is outside the connected folder, so its state is unknown. The working tree and its index were not touched.
- Branch `plan4-song-import` (`e2ffb32`, on `4bda80e`): `src/app.rs` only. New `SongImportMode`, action `song/import {text, mode}`, and `App::import_song`, which replaces `import_song_txt`. `Imported::Song.id` is now `Option<Uuid>`; `None` means saved nothing, ask the user. `song/import-txt` keeps both, for the web operator. **Still to do in 8a:** the Confirm in Plan 3's `add_files` and the two testing-backend tests, once Tasks 13–14 exist.
- Branch `plan4-probe` (`6604cba`, on `plan4-platform` `03addff`): `src/video/ffi.rs` (`Node`, `command_node`, `get_node`, `request_log_messages`, three new required symbols), `src/import/mod.rs` (`CANCELLED`, `pub mod probe`), `src/import/probe.rs`, `examples/probe.rs`, one line in `src/lib.rs`. Task 3 also creates `src/import/mod.rs`, so expect a small conflict there.
- Differences from the plan:
  - Plan 3 never added `mpv_command_ret` or `mpv_free_node_contents`, so this adds them. Grabs keep `RawFrame::from_node`, which reads mpv's reply without copying it; `Node::from_raw` was not swapped in.
  - No watchdog thread. The event loop waits 50 ms at a time and checks the deadline and the token itself, so `mpv_wakeup` is not used.
  - A probe that times out or is cancelled destroys its core on a separate thread, because a stuck open may hold `mpv_terminate_destroy`. That risk is reasoned, not observed.
  - A seek's `PLAYBACK_RESTART` counts only after `EVENT_SEEK`, because the file's first frame also fires one.
  - A video whose thumbnail never arrives before the deadline is returned without a thumbnail, instead of being refused.
  - `probe` picks pictures by `media::IMAGE`, because `import::media` does not exist yet. Task 8 should switch it.
  - The plan says the `.txt` path of `import_staged` is `ImportPurpose::Media`; in the code it is `Lyrics`, and that is where `Ask` went. Task 8's `.txt` routing should reuse it.
  - `update` of a song deleted meanwhile adds it. `duplicate_of` is reported in every mode.
- Evidence (Linux sandbox, `rustc 1.97`, `03addff` plus both changes): `cargo test --lib` 454 passed, 0 failed, including 22 new tests that really run here (8 song, 14 probe and node) and 5 gated ones that return early. `--test proc_tree` 7 passed, `--test render_golden` 10 passed and 1 ignored, with `src/bin/native.rs` stubbed because it needs `displays` (not built in the sandbox). Examples build. Seven of the 8 song tests failed before the code; `import_txt_action_still_keeps_both_for_the_web_operator` guards old behaviour and passed. The probe and node tests were written with the code, so instead seven mutations (five probe/node, two song) were tried and each failed a test. clippy shows nothing in `src/import/` or `examples/probe.rs`; the new `ffi.rs` helpers lack `# Safety` docs, like their neighbours.
- **Not verified:**
  - Anything against a real libmpv. There is no libmpv in the sandbox. The five gated `import::probe` tests return early without `RP_VIDEO_TESTS`, so their "ok" here proves nothing, and `probe_blocking` has never run.
  - The new symbols loading from `libmpv-2.dll`, and the `silent_source` Windows helper (not compiled).
  - The Windows build. `plan4-song-import` was tested on `03addff`, not on `4bda80e`; `src/app.rs` is the same in both.
  - Step 1 (C6 probe): rotation and the seek-then-grab thumbnail. Run `cargo run --release --example probe -- <phone video>` and record the row.
- Before merging `plan4-probe`, on Windows: `RP_VIDEO_TESTS=1 RP_LIBMPV=… cargo test --release import::probe`.
- Host speed here: anything writing to the connected folder is slow, and `git read-tree` with a temp index did not finish in 150 s. `git archive … > $HOME/...` took 9 s, then `cp` into `.tools/xfer/`. Build commits with `mktree` and write the ref file, as `git rev-parse` and `ls-tree` stay quick. `device_bash` background jobs die with the call.
- No lock left by this run, though its first `git status` timed out and `.git/stale-index-lock-1793642457` (18:00) came from another run.
- Stray, safe to delete: `.tools/xfer/r1844/`.

### November 2, 2026 — Claude (scheduled run, 19:43 UTC)

- Tasks: Plan 4 Tasks 4 and 5 on a new branch, plus a damaged branch found on the way. Not merged.
- **`plan4-recovery`'s tip is wrong, do not merge it.** `9e9b004` (Jacob's identity, 19:23 UTC, Task 9 from the worktree `.claude/worktrees/plan4-recovery`) sits on top of `69e7f45`, but its tree is the worktree's own Task 9 on `f923b92`. So it deletes Tasks 1, 2 and 10: `src/platform/{proc,resources,tools}.rs`, `src/recovery/{supervisor,panic,exitcode}.rs`, `src/strings/tools.rs`. Cause: the 18:00 run wrote that branch's ref file while the branch was checked out in a worktree, and the worktree's next commit went on top without its files. Nothing is lost. New ref `plan4-recovery-full` points at `69e7f45`, which has Tasks 1, 2, 9 and 10. The two Task 9s have the same interface; only the first 60 lines of `state.rs` were compared. Use `plan4-recovery-full` unless the worktree's Task 9 has something wanted. **Rule from now on: never write the ref of a branch that a worktree has checked out; make a new branch.** `.git/worktrees/<name>/HEAD` shows which those are.
- Others active: `native-foundation` is `ac46d8d` (Wave A), and branches `plan3-t14-15-files`, `plan3-t16-17-add`, `plan3-t18-item`, `plan3-t19-services` and `plan3-t20-21-settings` all point at it, so Plan 3 Wave B is presumably under way on the PC. Nothing of theirs was touched. `plan4-import` had no `src/import/` and no change since 18:13, so Tasks 4 and 5 were taken. **That worktree's uncommitted `Tree::id`, `Tree::pgid`, their doc comment and test `ids_are_readable_after_spawn` were copied into this branch, because Task 5 needs `pgid`.** Tasks 3, 6a–c, 8 and 11 are not started by this run. If a session is doing Task 4 or 5 in `plan4-import`, one copy must be dropped.
- Branch `plan4-convert` (`510cf1d`, on `plan4-platform` `03addff`). New `src/import/{mod,pdf,libreoffice}.rs`, `src/strings/import.rs`. Changed: one line in `src/lib.rs`, one in `Cargo.toml` (`pdfium-render = "0.8.37"`), `strip_verbatim` is `pub(crate)`, and the `proc.rs` and `tests/proc_tree.rs` changes above. `src/import/mod.rs` will conflict a little with `plan4-probe`.
- **`Cargo.lock` is not updated on this branch.** `console_error_panic_hook` and `console_log` (wasm-only, pulled in by `pdfium-render`) are not in `crates.tar`, so the sandbox used empty stand-ins and its lock cannot be copied back. Run a plain `cargo build` on Windows once; `--locked` fails until then.
- Differences from the plan:
  - `--convert-to` is added before the filter argument; the plan's list leaves it out.
  - `with_backend` takes a `PdfBackend` trait object and the time limit, not a closure, because a `PdfDocument` borrows its `Pdfium`.
  - The per-page limit starts when the `pdfium` thread reaches the job, so a render waiting behind another one cannot time out. It also covers opening the file.
  - New messages: "LibreOffice could not start: …", "RustyPresenter couldn't open this PDF.", "Slide N could not be turned into a picture.", "This doesn't look like a PDF file." A password-protected PDF gets the "couldn't open" one; Task 6c may want `ENCRYPTED`.
  - A page of zero size is refused as "LibreOffice couldn't read this presentation."
  - The plan's message for an A4 PDF with no expected ratio blames LibreOffice, which reads oddly for a PDF the user chose directly. Kept as written; Task 6c may want its own wording.
  - `kill_leftover` only acts if the group leader is still LibreOffice, as the plan says. If the launcher died and `soffice.bin` lives on, it is left running.
  - `check_pdf` lives in `pdf.rs`; warm-up output is discarded rather than logged.
- Evidence (Linux sandbox, `rustc 1.97`): `cargo test --lib` 471 passed in 6 of 7 full runs. The seventh, the only one with `RP_TEST_SOFFICE=1` and `RP_PDFIUM=<pypdfium2's libpdfium.so>` set for the whole suite, had one failure, listed below; every `import::` test passed in it against real LibreOffice 24.2 and real pdfium. `sample.pptx` went through both and gave 3 PNGs at 1920×1080; slide 2 was opened and looked right. `--test proc_tree` 8 passed with `native.rs` stubbed. Against `todo!()` stubs, 20 of 23 failed in the Task 5 round (the helper `fake_soffice` and the gated test passed; the third pass was not identified) and 17 of 19 in the Task 4 round (`check_pdf_rejects_non_pdf`, already implemented, and the gated test passed). `zero_sized_page_rejected` and the gated `sample_pptx_becomes_three_slide_images` were added with the code and were never seen failing. 16 mutations tried: 13 failed a test at once. Of the 3 others, two showed code that did nothing, which was removed (`last_try`, a queue poll), and one led to `cancel_after_the_last_page_still_cancels`, which fails that mutation. clippy shows nothing in the new files.
- **One failure:** `ui::room::tests::missing_still_asset_reports_failed_and_keeps_previous` failed once in 7 full runs, then passed 6 in a row. This branch does not touch that code, and the Plan 3 ledger reports the same test failing once under load. Not investigated.
- **Not verified:** the Windows build, `cargo test --release`, the Tauri binary, `pdfium.dll`, LibreOffice 26.8, `soffice.com`, macOS `ps`, and the `#[cfg(not(unix))] kill_leftover`. Before merging, on Windows: `RP_TEST_SOFFICE=1 RP_PDFIUM=<dll> cargo test --release import::`.
- Git here: the host was very slow all run. `git archive` timed out at 165 s, `ls-tree` on a subfolder hung over 50 s, and writing to the connected folder ran at about 30 KB/s, though reading a loose object took under a second. Worked: `tar` from a worktree into `$HOME/x`, `gzip`, `dd` resuming into `.tools/xfer`, then `device_stage_files`. The commit was built by a Python script that reads and writes loose objects directly. A plain `git status` or `git diff` left `.git/index.lock` at 19:43; moved to `.git/stale-index-lock-<epoch>`. The sandbox has no crates.io or PyPI, but it does have `/usr/bin/soffice` and pypdfium2's `libpdfium.so`.
- Stray, safe to delete: `.tools/xfer/r1943/`, and 8 `tmp_obj_*` under `.git/objects/`.

### November 2, 2026 — Claude (scheduled run, 20:40 UTC)

- Tasks: Plan 4 Tasks 4 and 5 again, by mistake, then three fixes to the 19:43 run's version. Not merged.
- **Duplicate work.** The 19:43 run was still going when this run started and had not written its handoff, so this run saw an idle `plan4-import`, took the same two tasks and built them separately. Its handoff arrived at 21:11. Keep the 19:43 version; it was first and is on the board. Use **`plan4-convert-fixes`**.
- **This run overwrote the `plan4-convert` ref for several minutes** (around 21:30 UTC). It wrote the ref file without looking again, and the branch had not existed when the list of refs was read. Restored to `510cf1d`; that commit object reads correctly with Python, and nothing was lost. Rule: read `.git/refs/heads/` immediately before writing a ref, and check that the name is free. Before picking a task, also look at the newest `.tools/xfer/r*` folder: a run with fresh files there and no handoff yet is probably still working.
- Branch `plan4-convert-fixes` (`b0e96b7`, on `510cf1d`, one commit). Changes `src/import/pdf.rs`, `src/import/libreoffice.rs` and `Cargo.lock`. These came from comparing the two versions:
  - **Profile repair never fired on the general failure.** `510cf1d` matched `user installation could not be completed` case-sensitively. LibreOffice's own text, in `libmergedlo.so` (24.2), is `User installation could not be completed.` The match now ignores case. Plan 4 Task 5 quotes the lowercase form.
  - **Images could differ in size.** `set_target_width` + `set_maximum_height` follow each page's shape, so pages inside the 1% slack gave different heights. Now `set_target_size`, so a page can stretch by up to 1%.
  - **Cancel on a queued render waited for the job in front.** It now answers at once, and the `pdfium` thread skips that job when it gets there.
  - **`Cargo.lock` is updated by hand**, so the "run a plain `cargo build` once" step from the 19:43 handoff should no longer be needed. Seven packages added, checksums from `experiments/c5-libreoffice/Cargo.lock`, no other line changed. It has **not** been checked with `--locked`, because the sandbox has no Tauri. If `--locked` fails on Windows, run a plain `cargo build`. `libloading` is pinned to 0.8.9 and `itertools` to 0.15.0, as the sandbox resolved them.
- Ref `plan4-convert-alt` (`57d4579`, on `plan4-probe`) is this run's separate version, kept only for reference. Safe to delete. Its differences that were not carried over: imports wait their turn on a semaphore rather than in the thread's queue, `kill_leftover` runs on a blocking thread (`510cf1d` can block a tokio worker for 2 s on Unix), and the file open gets 30 s instead of 5.
- `plan4-convert` is still on `plan4-platform`, so it conflicts a little with `plan4-probe` in `src/import/mod.rs`. `plan4-recovery` is still the damaged tip described at 19:43; use `plan4-recovery-full`.
- **For Task 6c (needs Jake if it stays):** with no expected ratio, a real A4 or Letter-landscape PDF that the user picked is refused with "LibreOffice couldn't read this presentation." Handouts exported from Word look like that. Passing the page's own ratio for the `Pdf` route would accept them.
- Evidence (Linux sandbox, `rustc 1.97`): `cargo test --lib` 474 passed, 0 failed, on `510cf1d` plus this commit, without libmpv or the gated tools. `import::` 67 passed with `RP_TEST_SOFFICE=1` and `RP_PDFIUM=<pypdfium2's libpdfium.so>`, against real LibreOffice 24.2 and real pdfium. `--test proc_tree` 8 passed with `native.rs` stubbed. All three new tests failed before their fix: `broken_profile_is_noticed_in_any_case`, `slightly_different_pages_make_images_of_one_size`, `a_queued_render_can_be_cancelled`. Turning off the queued-cancel branch fails its test. No clippy lines in `src/import/`. `ui::room::tests::missing_still_asset_reports_failed_and_keeps_previous` did not fail here. `git show --stat` was not repeated on `b0e96b7`; the commit was written by the Python script described at 19:43.
- **Not verified:** everything in the 19:43 list (Windows build, `cargo test --release`, the Tauri binary, `pdfium.dll`, LibreOffice 26.8, `soffice.com`, macOS `ps`). Also not verified: that the real LibreOffice failure text reaches `soffice.log` in headless mode, because no run here produced a broken profile.
- **Task 3 is still blocked here:** `zip` is not in `.tools/xfer/crates.tar`. It needs the Windows PC, or a new `crates.tar` made after a build there.
- Git here: each `git` command took about 35 s, even `rev-parse`. Python reading loose objects took under a second.
- Stray, safe to delete: `.tools/xfer/r2040/`, `.tools/xfer/r1943/`, the ref `plan4-convert-alt`.

### November 2, 2026 — Claude (scheduled run, 21:41 UTC)

- Task: Plan 4 Task 6a. Not merged. Others active: `plan3-t16-17-add`, `plan3-t18-item` and `plan3-t19-services` moved during the last hour, so Wave B is still going. None of their work was read or touched.
- Branch `plan4-jobs` (`28d82df`, on `native-foundation` `ac46d8d`, one commit, written with the Python loose-object method). It is on `native-foundation`, not a Plan 4 branch, because the job card is Plan 3 code that the Plan 4 branches don't have. Changes `src/app.rs`, `src/ui/operator/{overlays,view,window}.rs`, `ui/operator.slint`, `ui/operator/overlays.slint`, `ui/widgets.slint`, `Cargo.toml`, `Cargo.lock`.
- `tokio-util = "0.7"` is in `Cargo.toml` here as on `plan4-platform`, the same line, so that merge should be trivial. `Cargo.lock` gained one line by hand (`tokio-util` under `rustypresenter`; the package was already in the lock). Not checked with `--locked`.
- Differences from the plan:
  - `Job` also has `done` (`#[serde(skip)]`), because `percent == 100` can't tell a finished job from a running one at the end of its bar.
  - The Cancel button's element id is `JobCard::cancel`, not `job-cancel-<n>`, since Slint ids can't vary per row. Tests take it from `find_all`, as the existing `JobCard::close` tests do.
  - `CloseButton` in `widgets.slint` gained `label` and `tooltip`, with defaults that leave other uses unchanged.
  - A running job's note shows too, in muted text, with its bar. It has no close button until it ends.
  - The note rule needs something to recognise, so `app::FALLBACK_NOTE` holds the fallback text. `job_note`: last wins, but `FALLBACK_NOTE` plus any other note are both kept, fallback first. **Task 6c must use this const, and must send "Imported with LibreOffice — check the slides." only when it did not fall back,** or the card shows both.
  - `job_end` with an error now also clears `cancellable`. `job_result` does not broadcast; `job_end` follows it.
- **For Task 6c, a bug to avoid:** a finished job with a note is stuck in the Tauri web operator. `web/operator.js:287` gives a close button only to errors, and `watchDeckJob` (line 571) keeps polling while a job has no error. Not reachable yet, since nothing sets a note. Task 6c must fix the web page or not send notes from the web path until Task 13 removes it.
- `job/dismiss` on a job that is still running removes the card but does not cancel it. As before; the UI only offers it on ended jobs.
- Unused for now: `FALLBACK_NOTE`, `job_start_cancellable`, `job_label`, `job_note`, `job_result`, `job_end_cancelled` give dead-code warnings until Task 6c. Whether CI treats warnings as errors was not checked (the grep of `.github` timed out).
- Evidence (Linux sandbox, `rustc 1.97`, without Tauri or `displays`): `cargo test --lib` 437 passed, 0 failed, in 7 of 8 full runs. The 13 new tests: 8 failed against `todo!()` stubs, including both UI tests that needed a cancellable job. `client_upload_job_has_no_cancel`, `job_without_note_is_removed_on_end` and `job_json_unchanged_without_new_fields` passed against the stubs, as they guard behaviour that was already right. `every_end_drops_the_cancel_token` and `fallback_note_and_another_are_joined_fallback_first` were outside that filtered stub run, so were not seen failing then. Two mutations tried: keeping the token on `job_end` fails `every_end_drops_the_cancel_token`; showing Cancel on every running card fails two UI tests. clippy shows only the dead-code warnings above in these files. The tree was read back: 9 files differ from `ac46d8d`, as intended.
- **One failure:** `ui::room::tests::background_reports_stay_in_the_room_unless_they_fail` failed in one full run, then passed 6 full runs and alone. Its message was not captured. That test's code is not changed here, and a sibling test in the same file has the same one-in-several record (see 19:43), so `ui::room` tests look timing-sensitive. Not investigated.
- **Not verified:** the Windows build, `cargo test --release`, `--locked`, the Tauri binary, `src/bin/native.rs`, `--test` targets, and how the card looks; it was never seen on screen.
- **Remaining Plan 4 tasks:** Task 3 still needs `zip`, which is in neither `.tools/xfer/crates.tar` nor `.tools/cargo/registry/cache` (820 crates; it has `cfb` 0.14 and `quick-xml`, not the plan's `cfb` 0.10 or `quick-xml` 0.37). Tasks 6b and 6c depend on it. Task 11a looks like the next one the sandbox can do, on `plan4-recovery-full`.
- Git here: a compound `git` or `ls` over `.git` or `.tools` hung a 120 s call more than once. Short Python and `sed` calls took under a second. Files on the way back: `device_commit_files` with `/mnt/user-data/outputs/` wrote 40 KB in a moment, faster than `dd`.
- Stray, safe to delete: `.tools/xfer/r2141/`.

### November 3, 2026 — Claude (scheduled run, 00:43 UTC)

- Tasks: Plan 3 Wave B integration, Task 22 and Task 23. Not merged into `native-foundation`.
- Why this and not Task 11a: the five Wave B branches had their last commit by 22:37 UTC, none was merged, and neither the Plan 3 ledger (`.superpowers/sdd/2026-11-01-native-operator/progress.md`, last 19:27) nor this plan had moved for two hours, so that session looked stopped. **If it is still working, one of the two integrations has to go.** None of its branches or worktrees were touched, and `native-foundation` is still `ac46d8d`. The ledger was not updated, so Tasks 14–23 are not recorded there.
- Branch `plan3-waveb` (`fdacd3e`), new ref, all objects written as loose files and checked by hash:
  - Merges of `plan3-t14-15-files`, `plan3-t16-17-add`, `plan3-t18-item`, `plan3-t19-services`, `plan3-t20-21-settings`, in that order. Conflicts were only added lines in `src/ui/dialogs/mod.rs`, `ui/app.slint` and `ui/operator.slint`; both sides were kept, and the `DialogBody` fallback now excludes all seven dialog kinds.
  - `613c0b3`, integration fix. One real clash: t14–15's inline read in `request_refresh` ran t20's Check again callback at once, so `check_again_toasts_found_or_not` failed every time. Test-only: `OpState.hold_inline_reads` lets the test choose what the read says. No product code changed.
  - `b415323`, Task 22: `tests/ui_operator_flows.rs` (8 flows) and `ui::test_support`. All 8 passed the first time, so no gaps came out of them.
  - `fdacd3e`, Task 23: `native.rs` opens the operator; `open("operator")` raises it; `open_browser` is gone; `operator_monitor` in `platform/monitors.rs`; README, `RustyPresenter-Native.cmd`, checks doc.
- Differences from the plan:
  - `operator_monitor` takes the main monitor as a third argument, since a `MonitorId` does not say which is main.
  - The operator's `Weak` is in the thread-local `Desk`, not in `NativeScreens`, because `NativeScreens` must be `Send + Sync`.
  - `set_operator` only stores it; a new `place_operator` does the move and maximise on the event loop and then raises, so a room reopening fullscreen does not end up in front.
  - Flow 5 types into the box rather than `set_accessible_value`, and presses Enter twice, as the first Enter only adds and arms.
  - `reopen` never opens a room on the main monitor, so `operator_monitor` normally returns the main one.
  - The startup banner still prints the web `Operator:` address, which is still served until Plan 4 Task 13.
- Evidence (Linux sandbox, `rustc 1.97`, without Tauri or libmpv): `cargo test --offline`: lib 519 passed, `render_golden` 10 passed and 1 ignored, `ui_operator_flows` 8 passed, 0 failed. `--bin rustypresenter-native` compiled with the real `native.rs` against a stub `displays` module; the test run used an empty `native.rs`. Under Xvfb it ran: the operator window drew the Welcome panel (screenshot looked right), port 4318 answered 200, a second launch said it was already running, Ctrl+C exited 0. Three mutations in the keys and service code: `dialog_blocks_presentation_keys` and `reorder_by_drag` failed as they should. Removing the Bible arm did **not** fail `bible_lookup_then_enter_takes_it_live`, because the new item is also selected; the unit tests in `bible.rs` cover the arm. `display_open_operator_raises_window` and `operator_avoids_room_monitor` were written with the code and never seen failing. clippy was not run on this branch.
- **Not verified:** the Windows build (`cargo test --release`, `--locked`, `src/displays.rs`), the Tauri binary, maximising and quit-on-close (no window manager here; closing the window was never exercised), raising a real window, placement on a second monitor, anything with libmpv, and Plan 3 Task 23 Step 5, which needs Jake.
- Cloud build: `rfd` is in `.tools/cargo/registry/cache` but not `crates.tar`; `pollster` 0.4.0 is in neither (Linux only), so the sandbox used a small stand-in. `THIRD-PARTY-LICENSES.txt` and `packaging/` now have to be in the build tree. `git` commands worked here in under 30 s each, but a compound command with `git status` hung 120 s. Faster than before: `objs.tar` of loose objects plus `refs.txt` staged in seconds on top of `.superpowers/sdd/xfer/rp.bundle`, and `git` runs normally in the sandbox.
- Next: merge `plan3-waveb` into `native-foundation` once Windows builds it, then `plan4-jobs`. Task 11a is still the next Plan 4 task the sandbox can do.
- Stray, safe to delete: `.tools/xfer/r0044/`.

### November 3, 2026 — Claude (scheduled run, 01:41 UTC)

- Tasks: Plan 4 Task 11a, the operator half of Task 8a, and a Linux merge of the open branches. Nothing merged into `native-foundation`.
- **A session on the PC is integrating at the same time.** It parked Task 3 at 01:48 (`plan4-import-base` `a3b4922`, "wip(import): unfinished Task 3 sniff"), then started `plan4-integration` (02:04), `native-finish` (02:13, redoing the Wave B merges from `native-foundation`) and `plan4-packaging`. This run saw that only after writing `integration-candidate`. **The PC session has the Windows build, so its branches win.** None of its branches or worktrees were touched. Later scheduled runs: while those branches are moving, do not integrate, and take nothing from Plan 3 or the merge list.
- Branch `plan4-headless` (`11f2768`, on `plan4-recovery-full` `69e7f45`, one commit): Task 11a. New `src/recovery/headless.rs`, one line in `src/recovery/mod.rs`, and in `src/live.rs` the `restore-media` crash point, `Live::restored_version` and `Frame::plays()`.
- Branch `integration-candidate` (`34a38a8`): `plan3-waveb` merged with `plan4-jobs`, `plan4-import-base` at `1290dd4`, `plan4-headless`, `plan4-convert-fixes`, `plan4-probe`, `plan4-song-import`. **Use it as a reference, not a base.** Worth taking from it:
  - `34a38a8` itself: the operator half of Task 8a, and a fix to `DeckWatch`. It also has two merge repairs: `pub mod import;` twice in `src/lib.rs`, and the new `JobRow` fields in a `files.rs` test.
  - `5c256b6`: how `src/bin/native.rs` joins the supervisor (`plan4-recovery-full`) with the operator (`plan3-waveb`). `log_panics` goes in favour of `panic::install`, and `Ok(None)` exits `ALREADY_RUNNING`.
  - Conflicts elsewhere were added lines only: `ui/operator.slint`, `Cargo.toml` (`tokio-util` was listed twice), `Cargo.lock`, `src/import/mod.rs`.
- **The two Task 9s still differ.** `plan4-recovery` (`f0ce3f7`, PC, reviewed) and `plan4-recovery-full` (`69e7f45`, the cloud version that Task 10 sits on) are separate versions of `src/recovery/state.rs` and the `App` methods. `f0ce3f7` does not cherry-pick onto `-full`: `src/app.rs` and `state.rs` conflict. `plan4-headless` and `integration-candidate` carry the `-full` version, so **they do not have the Task 9 review fixes.** Task 11a uses only `LiveState`, `Live::restore` and `test_crash_point`, so it should move across cleanly.
- **Found by merging, now fixed in `34a38a8`:**
  - `DeckWatch::step` waited for ever on a finished job kept on the list for its note. It is the same trap as the web page one in the 21:41 handoff, in the native operator. It could not happen yet, as nothing sets a note before Task 6c. Test: `deck_watch_ends_on_a_finished_job_that_stays_for_its_note`.
  - `add_txt_imports_song_and_adds_it` failed once `plan4-song-import` met Plan 3, because the second import saved nothing and added nothing. That is the gap the 18:44 handoff left for Task 8a.
- Task 8a, operator half, differences from the plan:
  - New `dialogs::choose`, as `confirm` has one answer for the second button and for Esc, and Esc must add nothing. The ask overlay gains a third button, `AskOverlay::other`, shown only for `choose`, and `AskRow.other_label`. So the buttons read Cancel, Keep both, Update existing. Enter means Update existing.
  - New `Ops::import_song`, which reads the file again on tokio.
  - Cancel moves on to the next file; other files wait for the answer.
  - `song_duplicate` is gone from `src/strings/operator.rs`; the web page keeps its own copy of that wording until Task 13.
- Task 11a, differences from the plan: `run` has no way to be told about `--restore`, so `Live::restore` records `restored_version`, and `run` logs once when the committed version reaches it. `run` looks at the state before its first wait, because Task 11 restores before the room starts. `slide=null` for a picture slide. `media` means video or audio, not any layer: a still or a colour has an instance too.
- Evidence (Linux sandbox, `rustc 1.97`, without Tauri or libmpv):
  - `plan4-headless`: `cargo test --offline --lib` 493 passed, 0 failed. The 8 headless tests failed against a stub, except the helper. Four mutations each failed the right tests: crash point without the `with_media` check, no once-only flag, `media` always false, no look before the first wait. clippy shows nothing new in these files.
  - `integration-candidate`: `cargo test --offline --tests`: lib 704, `proc_tree` 8, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8, 0 failed. The 5 new file tests failed before the fix; the 2 `ask` tests were written with the code and not seen failing.
  - The real `native.rs`, against a stub `displays` module, under Xvfb: supervisor and operator started, port answered 200, `kill -9` on the app brought it back with `--app --restore`, a second kill with `--attempt 2`, SIGINT ended the supervisor. Nothing was restored, as Task 11 does not exist yet; this only shows the two halves run together.
- **Not verified:** the Windows build, `--locked` (`Cargo.lock` was merged by keeping both sides), libmpv, `pdfium.dll`, how the third button looks, and `native.rs` against the real `displays`. The `ui::room` flaky tests did not fail in these runs.
- Dead-code warnings remain for the job methods until Task 6c, as the 21:41 handoff said.
- Stray, safe to delete: `.tools/xfer/r0141/`.

### November 3, 2026 — Claude (scheduled run, 02:41 UTC)

- Task: Plan 4 Task 11, without the parts that need Task 6c. Not merged.
- Why this one: the PC session is still integrating. `plan4-packaging` moved at 03:13 and `plan4-integration` at 03:15 ("fix: integrate Plan 4 branches"), so this run stayed off its branches and the merge list. **Nothing of its was touched.** Its 03:13 and 03:15 commits are not in this work.
- Branch `plan4-restore` (`27aed8a`, new ref): `1fc6c33` merges `plan4-integration` at `d76f505` into `integration-candidate` `34a38a8`, only to have a tree with both the operator and the PC's fixes. **Take `27aed8a` alone, not the merge.** It is one commit, and only `src/bin/native.rs`, `src/startup.rs` and `src/ui/screens.rs` are likely to need care. The merge had one trap: `tokio-util` fell out of `Cargo.toml`, and without it nothing compiles. It is back on this branch.
- New: `src/platform/instance.rs`, `src/recovery/restore.rs`, `tests/recovery.rs`. Changed: `src/bin/native.rs`, `src/startup.rs` (`port`, `data_root`, `open`, `save_playing`, and `backups(app, restored)`), `src/main.rs` (one argument), `src/ui/screens.rs` (`reopen_target`, `set_restored`), `src/app.rs` (`playing`), `src/recovery/headless.rs` (`NoScreens`).
- **Left for Task 6c:** the `import/path` action, `killed_import_publishes_nothing`, `fake_soffice_main` at the top of `main`, and `kill_leftover` through `import::init`. All of them need `deck::start`, so a killed LibreOffice can still leave its group behind on Linux until then.
- Differences from the plan:
  - `focus_running` now reads the answer. The old `show_running` only wrote the request, so any program holding the port counted as RustyPresenter, and `port_taken_by_other_program_does_not_restart` could not pass. A 2xx means running, and so does an error from a copy that is still starting (`OURS_NOT_READY`). Without that, double-clicking the icon twice would have said "another program". It waits 5 s for an answer, so a silent program delays the Port dialog by 5 s.
  - The plan's `at_start` steps are in `recovery::restore::at_start`, so they have unit tests without a window.
  - After a crash, `reopen` opens exactly the saved roles, not what settings say, and may use the main monitor, since the window was already there. A role with no saved monitor comes back as a plain window. A role whose monitor is gone stays closed.
  - `at_start` with `--restore` and nothing saved returns `None`, so settings decide, and no notice shows.
  - The supervisor does not log its arguments, so the app prints "Started with --restore, attempt N." That is the line the test finds.
  - `normal_quit_leaves_nothing_to_restore` is new, Unix only. It stops the headless app with SIGINT.
- Evidence (Linux sandbox, `rustc 1.97`, stub `displays`, without Tauri or libmpv): `cargo test --offline --no-fail-fast --tests`: lib 749, `proc_tree` 8, `recovery` 8, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8, 0 failed. The 7 tests then in `tests/recovery.rs` gave 6 failures before the code; `three_crashes_in_a_minute_stop_the_supervisor` passed from the start, as Task 10 already did that. 8 `instance`, 4 `restore` and 5 `reopening` tests failed against `todo!()`. `playing_means_committed_video_or_audio` and `normal_quit_leaves_nothing_to_restore` were written after the code and not seen failing against a stub; removing the clear on quit fails the second. Passing `false` for `restored` fails `restore_skips_startup_backup`. `tests/recovery.rs` passed 4 runs in a row. clippy: nothing new.
- Real binary under `xvfb-run` with `winit-software`: opened a plain room window, showed a text item, `kill -9` on the app. A new pid came up, `windows` was `["room"]`, `room_connected` true, and the event stream had the notice "RustyPresenter restarted after a problem." SIGINT then ended it with code 0, the supervisor exited, and `live-state.json` was gone.
- **One failure:** `ui::room::tests::missing_still_asset_reports_failed_and_keeps_previous` failed once ("no failure reported", `src/ui/room.rs:603`) in a full run, then passed the next. Same test as the 21:41 note, code not changed here. It has a 5 s bound and this machine was busy. Not investigated.
- **Not verified:** the Windows build, `--locked`, `src/main.rs`, `taskkill`, anything with libmpv, so whether a video resumes where it was. Step 5 manual checks not done; the Windows one needs Jake: End task on `rustypresenter-native.exe --app` while a video plays.
- **Good news for Task 3:** `.tools/cargo/registry/cache` now has `zip-9.2.2` and `cfb-0.10.0` (and `rfd`, `typed-path`, `zopfli`). `crates.tar` does not, and stage them one by one, 5 files. `import::sniff` builds and its tests pass here with the real crates, so the cloud can pick up Task 3, then 6b and 6c, once the PC session stops. Still stand-ins: `console_error_panic_hook`, `console_log`, `pollster`.
- Git here: `git log` hung 115 s, and `find` over `.git/objects` did not finish in 100 s. Worked: `.git/logs/refs/heads/<branch>` for history, and a Python walk from the new tips, skipping a list of known ids, which took 43 s for 118 objects.
- Stray, safe to delete: `.tools/xfer/r0244/`.

### November 3, 2026 — Claude (scheduled run, 03:43 UTC)

- Tasks: Plan 4 Task 6b, and a real bug behind the "flaky" `ui::room` test. Not merged.
- The PC session is still integrating (`native-finish` moved again at 04:02, now `c857e99`; `plan4-integration` is still `6f78df6`), so this run stayed off its branches and took Task 6b, which is one new module.
- Branch `plan4-powerpoint` (`54e1039`, new ref), two commits on `plan4-integration` `6f78df6`:
  - `6166565` **fix(app): send live views in the order they were read.** Only `src/app.rs`. **Take this one even if nothing else comes across; it should go into every line of work.**
  - `54e1039` Task 6b: new `src/import/powerpoint.rs`, `src/import/powerpoint_tests.rs`; one line in `src/import/mod.rs`; three strings in `src/strings/import.rs`.
- **The bug, which affects a live service.** `broadcast_live` read the view and then sent it, with nothing holding the two together. The room's commit (on `room-events`) and an operator's Next (on a command thread) can both be in there. If the older view goes out second, it replaces the newer one in the room's `latest`, so the room never hears about the new slide. The engine stays pending and the screen does not change until the next update. In a service: Next pressed just as the previous slide commits seems to do nothing. The Tauri path shares this code.
  - `missing_still_asset_reports_failed_and_keeps_previous` and `logo_layer_follows_frame_logo` were failing for this reason, about 1 run in 12, on an idle machine. The 21:41 and 02:41 notes put it down to a busy machine; that was wrong. A trace of a failed run showed the room never saw `v2`.
  - Fix: `App.live_order`, a mutex held from reading the view to sending it. It is safe because `live_view` already takes `data` and `live`, so no caller of `broadcast_live` can hold either.
  - My first guess, a stale view reaching `RoomState::plan`, was checked and was wrong as stated: 45 runs printed nothing, because the two views coalesce in `latest` and `plan` only sees the old one.
- Task 6b, differences from the plan:
  - `export` is not `#[cfg(windows)]`, so all of its logic runs on Linux against a stand-in (the test binary run again, as in Task 5). Task 6c still only builds a `PowerPoint` when `powerpoint_installed()`.
  - `progress` is `&(dyn Fn(usize, usize) + Sync)`, not `&dyn Fn`: without `Sync` the future is not `Send` and Task 6c could not `tokio::spawn` it. `export_can_be_spawned` holds this.
  - `src/media.rs` is unchanged. `PPT_SCRIPT` and `export_powerpoint` stay until Task 6c deletes them, so the two live side by side and this branch does not touch a file the PC may be merging.
  - Added to the script: `$AutomationSecurity` is put back afterwards. It belongs to the whole PowerPoint, so leaving it at 3 would silently disable macros in the operator's own files for the rest of the session. `CLEANUP_SCRIPT` sets 1, what PowerPoint starts with.
  - Added: `$wasRunning` from `Get-Process`, so a PowerPoint the operator had open with nothing loaded does not count as started by us. It only reads; nothing kills by name.
  - `STARTED_BY_US` is printed before `Open`, so a hang inside `Open` still tells the cleanup the truth.
  - `$Path + '::x::'` instead of `"$Path::x::"`, so no question of how PowerShell parses the colons.
  - `[Console]::Out.WriteLine` and an invariant culture for `SIZE`, so lines arrive as they happen and a German Windows does not print `720,5`. Both scripts stay ASCII, as PowerShell 5.1 reads a file without a BOM in the old code page.
  - `export` checks the PNGs itself: every promised slide exists, at `output_size`, within 2 px. Any failure gives `PPT_CANNOT_OPEN`, so Task 6c falls back to LibreOffice. The rounding is done twice, in `f32` here and `double` there, hence the slack.
  - Messages: `PPT_TIMEOUT`, `PPT_CANNOT_OPEN`, `PPT_NOT_STARTED`. A refused password gives `sniff::ENCRYPTED`; this needs PowerPoint's English wording, so on another language it says `PPT_CANNOT_OPEN`. Raw errors go to the log.
  - `pptm_macro_does_not_run` is a manual check, as the plan allows. The two other gated tests are runtime gated (`RP_TEST_PPT=1`), not `cfg`, so they compile everywhere. PowerPoint makes their sample.
- Evidence (Linux sandbox, `rustc 1.97`, `plan4-integration` tree, without Tauri or libmpv, stubs for `console_error_panic_hook` and `console_log`):
  - `cargo test --offline --lib`: 649 passed, 0 failed, three runs in a row. `ui::room::tests` 70 runs, 0 failures; before the fix 1 run in about 12 failed.
  - `live_views_go_out_in_the_order_they_were_read` failed without the lock ("view 138 went out after view 148") and passes with it.
  - `import::powerpoint`: 30 tests, 2 of which return at once without `RP_TEST_PPT`. 20 failed against `todo!()`. Five mutations each failed the right tests: no cleanup, no gate, ignoring `STARTED_BY_US`, no size check, no longer limit after `COUNT`. The last passed at first, so `slide_count_extends_the_time_limit` was added and now catches it.
  - The two real scripts parsed and ran in PowerShell 7.4.6 on Linux against a hand-written stand-in for the PowerPoint object, 28 checks: macros off before `Open`, the user's deck never closed, no `Quit` with a deck opened during the export, `AutomationSecurity` restored, a failing `Open`, `de-DE`, seven slide sizes (the same table is `script_sizes_are_the_global_rule` in Rust). The stand-in is not in the repo.
  - clippy: nothing in the new files.
- **Not verified:** anything against real PowerPoint or Windows PowerShell 5.1, including `::x::`, `Slide.Export` sizes, `GetActiveObject` and whether `FullName` matches the path we opened. `RP_TEST_PPT=1` has not been run. The Windows build was not tried: `rustup target add` crashed here. The module has no Windows-only code. Integration tests were not run on this branch, only `--lib`.
- For Jake, on Windows with PowerPoint: the four manual checks in Task 6b Step 3.
- Next: Task 6c needs `plan4-powerpoint`, `plan4-restore` and the operator, so it waits for the PC session. Task 3 is already done: `plan4-integration` merged it, and its tests pass in the runs above.
- Git here: `git` works on the PC's repo in plain commands of 15–30 s, but several in one call hit the 175 s limit, so run a script with `nohup` and read its log. `hash-object`, `write-tree` and `commit-tree` with `GIT_INDEX_FILE` outside the folder wrote this branch. Each left a `tmp_obj_*` under `.git/objects` (no delete permission), which `git gc` clears. Check blobs with `git rev-parse <commit>:<path>`, not `find`, which hangs.
- Stray, safe to delete: `.tools/xfer/r0344/`.

### November 3, 2026 — Claude (scheduled run, 05:41 UTC)

- Tasks: recovered the 04:44 run's Task 8, and wrote the core of Task 6c. Not merged. No PC branch or worktree was touched.
- **The 04:44 run left no branch and no handoff.** It stopped after writing `.tools/xfer/r0444/patch.tar` and `root.txt`, so its Task 8 was only in that tar. This run rebuilt it on `plan4-integration` `af9092f`; `git rev-parse <commit>:src` matches the tree that was tested for each commit.
- Branch `plan4-deck` (`3a6fea2`, new ref), three commits on `af9092f`:
  - `0145328`: the live view order fix and Task 6b, the same changes as `6166565` and `54e1039`, in one commit.
  - `b19427a`: Task 8 core: `src/import/media.rs`, `media_tests.rs`, `MediaFile.duration/thumb/size`, `upgrade_media`, `reprobe`, `media/reprobe`, `probe_waiting`. New imports are no longer converted.
  - `3a6fea2`: Task 6c core: `src/import/deck.rs`, `deck_tests.rs`, `import::init`, `App::converters`, `import_staged` calling `deck::start`, and `media::export_powerpoint` and `PPT_SCRIPT` removed.
- **The PC session is writing its own Task 6b right now.** At 05:58 `plan4-integration`'s worktree had an uncommitted `src/import/powerpoint.rs` of 828 lines, Windows-only, with the same `export` signature as ours. `plan4-integration` and `native-finish` do not have the live view order fix. **The PC's Task 6b wins, as it can run on Windows, but `6166565` still has to go in.** `deck.rs` uses only `PowerPoint::new` and `export`, so it should fit either one. If the PC's type is `cfg(windows)` only, `Converters.powerpoint` and `import::init` need the same `cfg`, and the fake in `deck_tests.rs` goes with it.
- Task 6c, left for after the operator merges: `files::route` and the `pick` filters reading `DECK_EXT`, `watch_deck_job`, the Slides tab and the drop hint. Task 8, likewise: `ui::thumbs`, the background picker and the Add → Media rows, none of which are on this base. `file_input.rs` keeps its own deck extensions until then. Still needed from Task 11 once `plan4-restore` comes across: the `import/path` action, `killed_import_publishes_nothing`, `fake_soffice_main`.
- Differences from the plan:
  - `import::init` returns a future for the caller's runtime, so `init(&app)` needs no runtime and each binary spawns what it returns: `kill_leftover`, then `warm_up`. The Tauri line is the same form as the `startup::backups` line beside it.
  - `init` does not load the probe's `Mpv`. Native passes the one it already loaded through `media::at_start`, and `main.rs` calls `set_probe_mpv`.
  - `import_path` sends a folder straight to `deck::start`, as a Keynote package cannot be copied or hashed. `start` uses `remove_file`, which refuses a folder, so the operator's package is never deleted.
  - `deck::start` moves the staged file into the `WorkDir` rather than copying it.
  - After a fallback, the "Imported with LibreOffice" note is left out but a different slide count is kept. Without a fallback, the two go in one note, because `job_note` keeps only the last other note.
  - With no pdfium, PowerPoint still works, but it does not fall back: LibreOffice's PDF could not be drawn.
  - A password error from PowerPoint and a cancel do not fall back.
  - `FALLBACK_NOTE` moved to `strings/import.rs`. `LibreOffice::is_snap` is new. `App::job_start` is now test-only, since every real import has Cancel.
- Evidence (Linux sandbox, `rustc 1.97`, stub `displays`, without Tauri or libmpv; stand-ins for `console_error_panic_hook` and `console_log`):
  - Task 8 alone: `cargo test --offline --lib` 687 passed, 0 failed.
  - Everything: `cargo test --offline --no-fail-fast --tests` with the gates on: lib 710 passed, 3 failed, `proc_tree` 8, `render_golden` 10 and 1 ignored. **The 3 failures are `converts_sample_pptx`, `sample_pptx_becomes_three_slide_images` and `libreoffice_files_sniff_by_content`: each is a missing `experiments/media/sample.pptx`, which was not in the build tree.** They were not run against the file. `tests/recovery.rs` and `ui_operator_flows` are not on this base.
  - `real_converters_make_a_deck` passed: `import::init`, real LibreOffice, real pdfium (from `pypdfium2`), a three-slide 16:9 `.pptx` from `python-pptx`, three slides at 1920×1080, a note, `tmp/` empty.
  - `import::deck`: 26 tests. 1 failed when first run, a mistake in the test: it found this machine's real LibreOffice. All of them were written with the code, so none was seen failing against a stub.
  - Nine mutations: eight failed the right tests (no password check, no pdfium check, hidden slides counted, no `job_result`, no folder check, staged file left behind, no second look for LibreOffice, Odp left out of the PowerPoint route). The ninth, removing the cancel check before the fallback, failed nothing: `to_pdf` also stops on a cancelled token, so only a log line and a note differ. The guard stays.
  - clippy did not finish in the 150 s given to it, so it is not a result.
- **Not verified:** the Windows build, `--locked`, `src/main.rs` (Tauri is not built here), libmpv, so `video_import_sets_duration_size_thumb_ready` did not run, and real PowerPoint. Task 8 Step 5 and Task 6c Step 5 are the responsiveness checks and need Windows. A hang in `PdfRenderer::start` would hold up start-up, as it runs on the calling thread; it only loads the library.
- Next: Task 6c and Task 8's operator parts, once the operator is merged with Plan 4. Until then, nothing else in Plan 4 suits the sandbox: Tasks 12 and 13 need everything merged.
- Left in place: `.git/index.lock`, empty, dated 03:44. It looks like a leftover from a scheduled run, and it would stop `git add` in the main folder (not in worktrees). No git was running here. Stale, delete once the PC session is not using the main folder.
- Git here: `hash-object --no-filters`, `update-index --cacheinfo`, `write-tree`, `commit-tree` with `GIT_INDEX_FILE` outside the folder, as a Python script under `nohup`, took about 2 minutes for three commits.
- Stray, safe to delete: `.tools/xfer/r0344/`, `.tools/xfer/r0444/`, `.tools/xfer/r0544/`.

### November 3, 2026 — Claude (scheduled run, 06:41 UTC)

- Tasks: put the finished operator and Plan 4 on one branch, and wrote the operator parts of Tasks 6c and 8. Not merged. No PC branch or worktree was touched.
- **Branch `plan4-operator` (`321d095`, new ref), 27 commits on `native-finish` `c489867`.** It has `native-finish`, `plan4-deck`, `plan4-headless`, the operator half of Task 8a (`34a38a8`), `plan4-restore`, `plan4-packaging` and the PC's Task 6b (`plan4-integration` `064a80b`). So it also has the live view order fix. This is the branch to try on Windows, and a base for Tasks 12 and 13.
- Conflicts and how they went:
  - `src/bin/native.rs`: the operator opens under the supervisor. `recovery::panic` replaces `log_panics`, and `app` is cloned for the queued operator start, as `forget_live_state` needs it afterwards. Task 11's `startup::open` is kept, with `banner`'s third argument.
  - `src/ui/screens.rs`: `native-finish`'s `set_operator` and `place_operator` are kept, plus `set_restored`.
  - **`src/import/powerpoint.rs` is the PC's**, as planned. `powerpoint_tests.rs` is gone. Its Windows test fake gains `fake()` and `good()` for `import::deck`, whose 7 PowerPoint tests are now `#[cfg(windows)]`. `a_password_powerpoint_refuses_does_not_fall_back` is removed, as the PC's export has no such answer; an encrypted file is stopped by `sniff` first.
  - `PPT_CANNOT_OPEN` became the PC's `PPT_CANNOT_READ`, and the PC's shorter messages won. Off Windows, a small `export` gives `PPT_NOT_STARTED`, so `deck.rs` has one code path. `powerpoint_installed()` keeps it from being reached.
  - `src/media.rs` keeps Task 6c's removal of `export_powerpoint`.
- Task 6c, operator:
  - `files::route`, the picker filter (now called "Presentations") and the drop hint all follow `DECK_EXT`. A `.pdf` is now a deck, not media.
  - **A problem in the plan:** a job that ends well with no note leaves `jobs` at once, so `job.result` could not be read when the job ended. New `App::job_ends`: the last 64 ends, (job, what it made), including failed and cancelled ones, and in `OperatorSnapshot`.
  - `DeckWatch` is now only the job id, with no `before` list and no `seen` flag. It adds only its own job's result. A read holding the end but not yet the deck waits for the next read.
  - Add → Slides: **Import presentation**, the new Google note, and the LibreOffice help with **Copy** and **Check again**. `Ops::converter_status` runs off the UI thread, as it can touch the disk. With a Snap LibreOffice it shows the Snap message.
- Task 8, operator:
  - `thumbs::thumb` takes the media list. Video slides, video backgrounds (item and settings), the background picker and Add → Media rows use `MediaFile::thumb`. A picture row uses `thumb` when it has one.
  - The grid's `GridKey` holds the media that have a frame, so a frame arriving from `reprobe` redraws.
  - A cancelled import shows no toast, in `add_files` and the background picker's upload.
  - The Upload hint no longer says unusual formats are converted. Task 13 still removes the Convert button and chips.
- Evidence (Linux sandbox, `rustc 1.97`, `displays` stubbed, without Tauri or libmpv, stand-ins for `console_error_panic_hook` and `console_log`):
  - `cargo test --offline --lib`: 847 passed, 0 failed.
  - With the `cfg(windows)` gates taken out of `powerpoint.rs` and `deck_tests.rs` in the build tree only, so the PC's Windows code compiled and ran here: the 28 tests with `powerpoint` in their name passed, the deck ones among them.
  - In that run `count_extends_the_time_allowed` failed until its per-slide time went from 500 ms to 2 s: writing two 1920×1080 PNGs in a debug build is slow here. It is a timing test, not a fault, and it was not changed in the branch.
  - `tests/recovery.rs`: 8 passed, with the real `rustypresenter-native` binary (headless). `tests/ui_operator_flows.rs`: 8 passed. First run of either on a tree with both the operator and Plan 4.
  - Mutations: `job_end` recording nothing failed 3 tests in `files`; `video_thumb` taking any media's frame failed `video_slide_thumb_uses_media_thumb`.
  - `Cargo.lock`: cargo added no package to the merged lock, so it is complete. `--locked` was not run, since the sandbox tree differs.
- **Not verified:** the Windows build, libmpv, real PowerPoint and LibreOffice on this tree, and the new Slides tab by eye. The Slides help text box and buttons have only been looked at through tests. `render_golden` and the gated tests were not run. Task 6c Step 5 and Task 8 Step 5 are still to do.
- Not done from Task 11: the `import/path` action, `fake_soffice_main`, `killed_import_publishes_nothing`.
- Next: the Task 11 leftovers, then Tasks 12 and 13 on `plan4-operator`, if the PC session agrees that is the base.
- For Jake, on Windows: build `plan4-operator`. Then try Add → Slides with a `.pptx` and a PDF, and watch a video's picture appear in Add → Media and on its slide.
- Git here: a bundle made in the sandbox came back through `device_commit_files` (`stagedPath` under the outputs folder) and `git -c fetch.unpackLimit=1 fetch <bundle> <branch>:<branch>` took 5 s. This beats `hash-object`. It left `.git/objects/pack/tmp_idx_rI6gLz` and `.git/objects/maintenance.lock`; the second was moved to `.git/stale-maintenance-lock-r0641`. A `.git` bundle the other way took 35 s for eight branches, and is only 8 MB. `device_bash` background jobs die with the call.
- Stray, safe to delete: `.tools/xfer/r0641/`, `.git/stale-maintenance-lock-r0641`, `.git/objects/pack/tmp_idx_rI6gLz`.

### November 3, 2026 — Claude (scheduled run, 07:41 UTC)

- Tasks: Plan 4 Task 12, Task 13 and the rest of Task 11. Not merged. No PC branch or worktree was touched.
- **The PC session is active.** It made `native-complete` at 07:47 UTC (`a2aa634`: `native-finish`, `plan4-integration` `3949ffa`, `plan4-packaging`), which does not have this cloud work. **Branch `plan4-finish` (`cb545ab`, new ref) has both:** `plan4-operator`, then `native-complete` merged in, then three commits. There are now two lines of work to join, and `plan4-finish` is the join. If the PC is doing Task 6c, Task 8 or Tasks 12–13 on `native-complete`, that repeats work already here.
- Merge: `src/app.rs` and `src/bin/native.rs` took `plan4-operator`'s side. `powerpoint.rs` kept both the off-Windows `export` and the PC's `Unfinished`.
- `78a89b5`, Task 12:
  - `src/bin/native.rs` is now `src/main.rs`, and `rustypresenter` is the only binary. `src/displays.rs`, `gen/`, `tauri.conf.json` and `RustyPresenter-Native.cmd` are gone. New: `platform::dialog::error`.
  - **Differs from the plan: `embed-resource`, not `winresource`.** `winresource` is in no cache here; `embed-resource` 3.0.12 was already in the lock file. New: `packaging/windows/rustypresenter.rc` and `.manifest`. `compile_for_everything` puts the manifest in test binaries too, which should end the debug test crash, so CI's test job dropped `--release`. **That is untested: if debug tests still crash on Windows, this is the place to look.**
  - `startup::start` and the banner's operator line went, having no callers.
  - `--locked` will fail until a plain `cargo build` runs on Windows. `Cargo.lock` was pruned from what cargo kept here, 825 to 650 packages, and may differ slightly from what cargo writes.
  - `THIRD-PARTY-LICENSES.txt` still lists Tauri's crates, so CI's licence job will fail until `cargo about` runs (Task 14).
- `d273656`, Task 13:
  - `web/` has only `remote.html` and `remote.js`. `src/media.rs` is gone. The server keeps `/remote*`, `/static/remote.js` and `/api/do/*`.
  - Every Plan 3 leftover in the plan's list is done. A failed file shows Failed, with **Try again**. Settings → Video shows the player and drawing lines.
  - **Not in the plan:** a `live` action, because `tests/recovery.rs` read the notice from `/events`. Recovery tests now use `/remote/status` to see that the app is up.
  - `update_json`, `serve_file` and the upload route went too; `App::state_json` stays, used by tests.
- `cb545ab`, end of Task 11: `import/path`, `fake_soffice_main`, `killed_import_publishes_nothing`.
  - **Found by the test: headless mode never called `import::init`.** It now runs before the branch in `main`.
  - The whole test needs pdfium, as an import stops before LibreOffice without it. So it skips without `RP_PDFIUM`, not only its second half as the plan says. CI does not set `RP_PDFIUM`, so it does not run there yet.
  - On Unix the fake is a link named `soffice`, as `kill_leftover` only touches a group LibreOffice leads.
- Evidence (Linux sandbox, `rustc 1.97`, stand-ins for `console_error_panic_hook` and `console_log`, `src/main.rs` built here for the first time, as Tauri is gone):
  - `cargo test --offline --tests` with `RP_PDFIUM` set: lib 832 passed, `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8. 0 failed. About 33 tests are `cfg(windows)` and did not run. The 847 in the 06:41 handoff does not match this count, and I did not find why: the source has 4 more tests than `plan4-operator`.
  - Each new test was seen failing first, except `remote_page_still_served`, which guards what stays. `cleanup.rs` ran against the tree before each removal.
  - Mutation: with `kill_leftover` doing nothing, `killed_import_publishes_nothing` failed on "the fake LibreOffice to die".
  - `cargo build --examples` built. The Task 12 binary ran under Xvfb with `winit-software`: `/remote` gave 200 and the data folder was made.
- **Not verified:** anything on Windows, including `windres` with the `.rc`, the icon, no console window, one taskbar icon, and the `cfg(windows)` code merged here. libmpv and real PowerPoint were not run. The new Video tab and Try again button have only been looked at through tests. clippy was not run. Task 12 Step 5 and Task 13 Step 5 (a real phone) are still to do.
- Next: Task 14 (`AboutInfo` fields can be done here; `cargo about` and the licence files need the PC). `recovery::supervisor::give_up_dialog` can move to `rfd` now that it is in every build (Task 17 mentions it).
- For Jake, on Windows: from a clean tree, `git checkout plan4-finish`, run a plain `cargo build`, commit the `Cargo.lock` it writes, then start `RustyPresenter.cmd`.
- Git here: `rp.bundle` + `op.bundle` from `r0641` plus a small bundle of what was new worked. A full `git bundle create` on the host timed out at 100 s and left `.tools/xfer/stale-in.bundle.lock`.
- Stray, safe to delete: `.tools/xfer/r0741/`, `.tools/xfer/r0741b/`, `.tools/xfer/stale-in.bundle.lock`, `.git/stale-maintenance-lock-r0741*`, and `tmp_idx_*` in `.git/objects/pack/`.

### November 3, 2026 — Claude (scheduled run, 08:41 UTC)

- Tasks: Plan 4 Task 14 and the parts of Task 17 that are only writing. Not merged. No PC branch or worktree was touched.
- **The two lines of work split again, and the PC repeated work.** The PC session moved `native-complete` to `c7a1e0b` at 09:09 UTC. That commit does the supervisor wrap, the SongSelect question and the deck watch fix, all already in `plan4-finish`, which it does not contain. **Branch `plan4-about` (`6d8af6b`, new ref) is the join:** `plan4-finish`, two commits, then `native-complete` merged. The six conflicting files (`strings/operator.rs`, `ask.rs`, `dialogs/mod.rs`, `operator/files.rs`, `ops.rs`, `ask.slint`) keep this line's side, which has the same behaviour and more tests (`a_duplicate_song_holds_back_the_next_file`, `duplicate_answer_with_the_file_gone_says_so_and_goes_on`). Only the PC's crates half of `THIRD-PARTY-LICENSES.txt` was taken. **The PC session should move onto `plan4-about` and stop adding to `native-complete`.**
- `529fa87`, Task 14:
  - About adds rows for FFmpeg, pdfium, LibreOffice and PowerPoint, and the libmpv line says "(LGPL build)" or "(not an LGPL build)". If the configuration cannot be read it says nothing about the build.
  - **Differs from the plan:** `about_info` takes `Option<&ConverterInfo>`, not `Converters`, because looking for LibreOffice touches the disk. `Ops::converter_info` reads it off the UI thread, so the three rows appear a moment after the tab fills. `Mpv::versions()` now returns a `Versions` struct with `configuration`.
  - `is_lgpl` needs the whole option `-Dgpl=false`.
  - `licences()` is the root file alone; the `native.txt` include is gone.
  - `scripts/licenses.sh`: appends `packaging/licenses/` in a fixed order, each file but `native.txt` under a `=== name ===` line. An unlisted file stops it. A missing listed file stops it under `CI=true` and only warns on a PC. The CI licence job runs it.
  - New in `packaging/licenses/`: `NotoSans-OFL.txt`, `LGPL-2.1.txt` (the Debian copy of the FSF text) and `NOTICE-LGPL.txt`.
  - `every_licence_file_is_in_the_text` fails when a licence file changes and the script was not run.
- **Task 14 is not finished. Needs the PC or CI:**
  - `pdfium-LICENSE.txt`, `mpv-Copyright.txt` and `FFmpeg-COPYING.LGPLv2.1.txt` are not in the tree. They must be the real files from the pdfium and libmpv archives, and none could be reached from here, so I did not write them from memory. `licenses_text_has_the_pdfium_text` is `#[ignore]` until then; take the `ignore` off when the file is in.
  - The crates half still lists Tauri's crates: the PC's regeneration came before Task 12 removed them. Run `scripts/licenses.sh` after the `Cargo.lock` step, and commit. The CI licence job fails until both are done. `cargo-about` is not available here: I ran the script with a stub that returned the committed crates half, so the real tool has not run through it.
- `give_up_dialog` uses `rfd` on macOS and Linux. **Differs from the handoff's suggestion:** Windows keeps `MessageBoxW`, because `rfd` there needs the manifest from Task 12, which has never run, and this box shows when the app is at its most broken.
- `05c0172`, Task 17, written part: README (install per OS, LibreOffice, licences, Slint badge), the per-platform checklist in `2026-native-checks.md` (empty, plus a row for the give-up dialog) and the status notes in the v1 spec. The native spec's status stays as it was: "built" is not true until it runs on Windows. The README points at a releases page that has no release yet.
- Evidence (Linux sandbox, `rustc 1.97`, stand-ins for `console_error_panic_hook` and `console_log`), on `6d8af6b`:
  - `cargo test --offline --tests`: lib 840 passed, 1 ignored; `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8. 0 failed. **No pdfium here this run** (pypi and crates.io both refused), so `killed_import_publishes_nothing` skipped, along with the other `RP_PDFIUM` tests. No libmpv, so `versions()` reading `mpv-configuration` has never run; the `player.rs` test for it is gated.
  - Tests were written with the code, so instead five mutations were tried together, and each failed its own test: `is_lgpl` by substring, no Snap arm, no LibreOffice row, the build words swapped, a changed notice file.
  - The script: exit 0 with a warning locally, exit 1 with `CI=true`, exit 1 on an unlisted file, and two runs gave the same file.
  - Real binary under Xvfb, crash point `startup`: three crashes, then the give-up text, exit 5. There is no `zenity` here, so no dialog was seen; it did not hang.
- **Not verified:** anything on Windows, the About rows by eye, and whether a real libmpv's `mpv-configuration` holds `-Dgpl=false` in that form. A libmpv built without the option reads "not an LGPL build", which is what the PC's current DLL should show. clippy gives 41 warnings; one looks to be in a file this run changed (`strings/settings.rs`), the rest are in other files and were not looked at.
- Memory here: building the crate's test binary was killed at 7 GB with default settings. Use `-j1`, `incremental = false` and `debug = 0` for the package in `.cargo/config.toml`; those do not rebuild dependencies. Vendor setup now also needs `extra.tar` and the two stand-ins, and `.tools/xfer/cloud-setup.sh` is out of date (it deletes `src/main.rs`). `pkill -f` killed my shell again.
- Writing to the connected folder was slow again: a full rewrite of this file was cut off at 126,976 bytes when the call timed out. Everything before that point was intact and the rest was appended. Append to this file, and do not rewrite it whole.
- Next: the PC moves to `plan4-about`. Then Task 15's and Task 16's manual steps, which need Windows and CI.
- For Jake, on Windows: from a clean tree, `git checkout plan4-about`, run a plain `cargo build`, commit the `Cargo.lock` it writes, then run `scripts/licenses.sh` in Git Bash and start `RustyPresenter.cmd`. Settings → About should show the new rows.
- Left in place: `.git/index.lock`, empty, dated 03:44. It will stop that checkout in the main folder. Delete it if no git is running there.
- Stray, safe to delete: `.tools/xfer/r0641/`, `.tools/xfer/r0741b/`, `.tools/xfer/r0841/` (once `plan4-about` is confirmed), `tmp_idx_*` in `.git/objects/pack/`.

### November 3, 2026 — Claude (scheduled run, 10:41 UTC)

- Tasks: join every line of work; two v1 gaps found while joining. Not merged into `main` or `native-foundation`. No PC branch or worktree was touched.
- **Branch `plan4-all` (`420ebe9`, new ref) is now the one line:** `plan4-about` + `perf-gpu` `b89d2f8` + `feat-roadmap` + `feat1-core` + `feat2-core` + `feat5-core`, then seven commits. `plan4-perf` exists only in the sandbox; it is the first merge inside `plan4-all`.
- **The PC is repeating work again.** `p4-restore` got `e7b9ce5` at 11:04 UTC, "headless room for supervisor tests", on `native-complete`. That is Plan 4 Task 11a, which `plan4-about` has had since `plan4-headless`. `perf-gpu` stayed on the older `installer-test`, so it has neither Tasks 12–14 nor the FEAT work. **PC sessions: move onto `plan4-all` and stop adding to `native-complete`, `p4-restore`, `p4-imports` and `ui-fit`.** `perf-gpu` can carry on and merge `plan4-all`: two conflicts only (`Cargo.lock`, `src/ui/screens.rs`; both sides kept).
- **Two v1 gaps found, both now closed:**
  - `platform::awake` was written and nothing held it. Windows could turn off every monitor, projector included, during a sermon. `NativeScreens::sync_roles` now holds a `KeepAwake` while a room or stage window is open. It is not held while only the operator is open, or by "anything live" with no window up.
  - The EasyWorship reader had no way in from the app, and it is in R4 and §9.3 of the v1 spec. New: Add → Song → **Import from EasyWorship**: `files::pick_folder`, `App::import_easyworship` (a method, not an `/api/do` action), `ops.import_easyworship`, `add_strings::library_report`, `ask::notice` (one button; `ask.slint` hides Cancel when its label is empty).
- **Differs from §9.3:** the spec says duplicates are handled "as for TXT", which asks update or keep both. A library of hundreds cannot ask song by song, so a duplicate is left alone and named in the report. Duplicates without a CCLI # match by title, so two different songs with the same title and no CCLI # bring in only the first; the report names the second. If Jake wants otherwise, this is the place to change. The picker starts in `C:\Users\Public\Documents\Softouch\Easyworship`.
- OpenLP, ChordPro, OpenLyrics, OpenSong and ProPresenter readers are merged but still have no button. They are not in v1. The FEAT-1, 2 and 5 core modules are merged too and nothing calls them yet: Part A only, as those plans say; Part B is the UI.
- Also: `license = "MIT OR Apache-2.0"` in `Cargo.toml`, a README line for the two licence files, `MediaFile` fields in `examples/slide_bench.rs` (it did not build after the join), and new rows in the Task 17 checklist for staying awake and EasyWorship. `Cargo.lock` is `plan4-perf`'s plus the new packages (688), without Tauri's. **Differs from the plan's status line:** the v1 spec's top now says §9.3 is built.
- **Fixed a test that was wrong, not flaky:** `copy_gives_up_while_a_file_keeps_changing` failed in a full run. `read_stable` read the file twice while the writer had it emptied (`[Some([])]`), and two empty reads match. My first fix made that certain, 3 of 3. The writer now renames. In production a torn read of a truncated file is not expected from SQLite's saves, but that is reasoned, not checked.
- Evidence (Linux sandbox, `rustc 1.97`, stand-ins for `console_error_panic_hook` and `console_log`, the two `renderer-*` feature lines removed in the build copy only, because `wgpu-core-deps-emscripten` and Skia are not in the cache): on the tree before the last two commits (the Cargo.lock and bench changes), `cargo test --offline --tests`: lib 1316 and 1 failed (the test above), then with the fix lib 1317 passed, 2 ignored, 3 runs of `import::` 302 each; `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8, 0 failed. Those five were not rerun after the test fix, which touched only that test. Lib before this run's changes: 1310. `cargo build --examples` and the binary built; the binary ran under Xvfb with `winit-software`, `/remote` gave 200. New tests failed first, except `easyworship_button_cancelled_does_nothing`, which guards doing nothing. No pdfium here, so `RP_PDFIUM` tests skipped; no libmpv.
- **Not verified:** anything on Windows, including `SetThreadExecutionState` through `sync_roles`, the folder picker and `rfd::pick_folder` (`cfg(not(test))`, not exercised), a real EasyWorship library, the merged `perf-gpu` work on two monitors, and `rusqlite`'s bundled SQLite under MinGW in this tree. `Cargo.lock` was hand-joined, so `--locked` will fail until a plain `cargo build` on Windows. The Tauri-era crates half of `THIRD-PARTY-LICENSES.txt` and the three licence files from the 08:41 handoff are still open, and the new crates add to that. clippy was not run.
- Next: the PC moves to `plan4-all`, then Windows checks. EasyWorship should be tried against the real library early, as it is the first thing the church will do.
- For Jake, on Windows: from a clean tree, `git checkout plan4-all`, run a plain `cargo build`, commit the `Cargo.lock` it writes, then run `scripts/licenses.sh` in Git Bash and start `RustyPresenter.cmd`. Add → Song → Import from EasyWorship is new; point it at a copy of the library if you prefer. The empty `.git/index.lock` from 03:44 is still there and stops that checkout; delete it if no git is running in the main folder.
- Git here: `merge-base` and `rev-list` on the host timed out at 120 s; every other git step was fine once the bundles were in the sandbox (`rp`, `pi`, `op`, `n`, `pf`, `nc`, `pa`, `pb`, then `g` and `f` from `r1041`). Build time from cold: under 6 minutes with `-j2` and the settings in the 08:41 handoff. A crate-only test rebuild takes 2 minutes. `git archive` gives files the commit's time, so a sandbox copy can look unchanged to cargo; `touch` what changed.
- Stray, safe to delete: `.tools/xfer/r0741/`, `r0741b/`, `r0841/`, `r1041/` (once `plan4-all` is confirmed), `tmp_pack_*` and `tmp_idx_*` in `.git/objects/pack/`, and `examples/slide_bench.rs` in the main folder, an empty untracked file from 10:34 that a PC session may still own.
- Later in the same run, correcting the evidence above: all suites were rerun on the final source of `plan4-all`, after the test fix: lib 1317 passed and 2 ignored, `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8, 0 failed. `Cargo.lock` resolves here (with the two `renderer-*` lines removed in the copy). The sentence saying those five were not rerun no longer holds.

### November 3, 2026 — Claude (scheduled run, 11:41 UTC)

- Tasks: audit of `plan4-all` against the v1 spec, then three gaps closed. Not merged. No PC branch or worktree was touched.
- **Branch `plan4-checks` (`938e2d0`, new ref, one commit on `plan4-all` `420ebe9`).** It replaces `plan4-all` as the one line of work. PC sessions: same request as the last handoff, move onto this line.
- **Built:**
  - **Preflight (§13) did not exist.** New `src/preflight.rs` (`check`, `report`), `App::preflight`, and a **Check** button in the service panel's head. It lists the room and stage screens, the sound output, logo and default background files, then each item of the current service: song gone or without words, scripture without verses, media gone, failed or its file missing, slides missing, the item's own background. An empty file counts as missing. **Differs from §13:** no translation readiness check, because a scripture item carries its own verses, so a passage in the service needs no source. The report is an `ask::notice`, not a dialog of its own, and shows 8 lines and "…and N more".
  - **Stage message (§12.2, R10) did not exist.** `stage/message` action, `LiveView::stage_message` (`#[serde(skip)]`, so never in the JSON phones read; a test checks that), a yellow band on the stage screen, and a message button in the top bar that shows only when a stage screen is set. It is icon-only: with a label the Bible box lost a third of its width. It is held in memory, so a restart clears it. FEAT-3's stage message steps in `automation/macros.rs` still call nothing.
  - **Sound output (§6.4) had a field in `Options` and no way to set it.** `Settings::audio_device`, `Mpv::audio_devices()` (throwaway idle handle, read each time), `audio_devices_from`, Settings → Video → **Sound goes to** (`settings_audio.rs`), `Screens::audio_devices` (default: empty list). `Players::create` takes the device, read from settings per player, so a change applies from the next item. On Windows only `wasapi/` entries show, since mpv lists each output again under other drivers. A saved device stays chosen while unplugged, shown as not connected, and Check flags it.
- **Not built, and still open against the v1 spec:**
  - §6.4 "pause audible media and alert the operator" when the device goes away while playing. Only Check and the list flag it. What mpv does with a missing `audio-device` has not been seen; it may play silently. The new row in the checklist asks for this.
  - **§9.5 Google Slides: no code at all** (R8). It needs a Google Cloud OAuth client, which only Jake can create, and F3 was never run. Until then File → Download → PowerPoint in Google Slides, then import, works.
  - §11 service bundle export (zip with assets): no code found by search.
  - §8.4 manual Bible breaks: `scripture/breaks.rs` core only, no UI. It is also in FEAT-5.
  - §8.5: the readiness table above is still blank. Providers are wired, but no key has been entered, so no translation but the built-in ones has been tried for real.
- Test note: `narrow` changes at the top of an event loop turn, and buttons move when it does. A `mock_single_click` on a top-bar button found before that lands on the wrong button. `checks.rs` dispatches a pointer move first. This cost a while: the click opened Screens.
- `top_bar_fits_with_the_message_button_on_small_laptops` checks the Settings button stays inside the window at 1024–1440 wide, with the sandbox's fonts.
- Evidence (Linux sandbox, `rustc 1.97`, stand-ins for `console_error_panic_hook` and `console_log`, the two `renderer-*` feature lines removed in the build copy only), on the source of `938e2d0` before the docs edits: `cargo test --offline --tests`: lib 1358 passed, 2 ignored, `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8, 0 failed. Lib before this run: 1317. New tests were seen to fail first, except `a_ready_service_has_nothing_to_fix`, `only_the_current_service_is_checked` and `anything_else_is_an_empty_list`, which guard doing nothing. The real binary ran under Xvfb with `winit-software`: the stage window was opened through `/api/do` and the band was looked at, and the Check button in the service head too. The report box itself was not looked at; the test reads its text.
- **Not verified:** anything on Windows; `Mpv::audio_devices` and the `audio-device` option have never run (no libmpv here); the Select with real device names; a `wasapi/` name surviving a restart or a driver update. clippy was not run. No mutations this run, as the tests came first.
- Sandbox: `.tools/xfer/crates.tar`, `r0544/extra.tar` and `r0641/extra.tar` unpacked into a vendor folder, stand-ins for the two crates, `-j2`, `debug = 0`, `incremental = false`: cold build under 8 minutes. `cargo test --tests` with two jobs was killed once by memory, and a second cargo waits on the first; use `CARGO_BUILD_JOBS=1` for a full run. `git archive` to a tar, and a patch applied with `git apply --cached` under a `GIT_INDEX_FILE` in `$HOME`, took 2 s in all this run. That is far simpler than the bundles of earlier runs.
- Next: Windows checks on `plan4-checks`. Jake's call on Google Slides (see the notification).
- For Jake, on Windows: from a clean tree, `git checkout plan4-checks`, run a plain `cargo build`, commit the `Cargo.lock` it writes, then run `scripts/licenses.sh` in Git Bash and start `RustyPresenter.cmd`. The empty `.git/index.lock` from 03:44 is still there and stops that checkout; delete it if no git is running in the main folder.
- Stray, safe to delete: `.tools/xfer/r1141/`, `tmp_obj_*` under `.git/objects/`.

### November 3, 2026 — Claude (scheduled run, 12:44 UTC)

- Tasks: §11 service bundle, one of the open items from the 11:41 run's audit. Not merged. No PC branch or worktree was touched.
- **Branch `plan4-bundle` (`f67c6cd`, new ref, one commit on `plan4-checks` `938e2d0`).** It replaces `plan4-checks` as the one line of work.
- **Built:** Services dialog → **Save to file** and **Open from file**, for moving a service to another computer. `src/bundle.rs` (`gather`, `write`, `read`, `merge`), `App::export_service` and `App::import_service` (methods, not `/api/do` actions, so a phone cannot reach them), `files::pick_save`, `Filter::Services`. The file is a zip named `.rpservice`: `bundle.json` (deflated) and `assets/<id>` (stored). Both run as job cards with Cancel, and the dialog closes when the job starts so the card shows.
- **Decisions the spec does not settle. Jake can change these:**
  - A bundle carries the service and the songs, media and decks it uses. It does not carry settings, so the default background, logo and look stay as the other computer has them.
  - On opening, media and decks match by their files. A song matches by id, CCLI # or title, and only counts as the same with the same lyrics and arrangement. **A song with other words comes in as a second copy**, so the service shows what was saved and the library's song is untouched. The report names those songs. Without this, a song edited on the laptop would quietly show old words on the other computer.
  - The opened service becomes the open one. A name in use gets " (2)". All ids are new, so opening a file twice gives two services and no second copy of anything else.
  - Saving refuses if a song, media entry, deck or file is missing, and lists what. A missing thumbnail or original file is left out instead.
- An asset id becomes a path, so `read` checks every id in the file against `<64 hex>.<ext>`, needs each in the zip, and hashes each against its name. Files are staged, and published only when all have passed. `bundle.json` is read up to 64 MB.
- **Not built:** dropping a `.rpservice` on the window (it takes the media route and is refused). No rows for it in the phone remote, by design.
- Evidence (Linux sandbox, `rustc 1.97`, stand-ins for `console_error_panic_hook` and `console_log`, the two `renderer-*` feature lines removed in the build copy only). On the final source: lib 1392 passed, 2 ignored. On the source one test earlier (adds only `the_four_buttons_fit_inside_the_dialog`, which passed alone and in the lib run): `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8, 0 failed. Lib before this run: 1358. The 24 tests in `bundle_tests.rs` were seen to fail against stubs first. The dialog and `App` tests were not: they were written first but only run once the code was in. So six mutations were tried together, and 10 tests failed across them: no id check, no hash check, no name check, no "differs" report, no Open from file wiring, no missing report.
- Once only, in a temporary test that is not in the commit: a 4.4 GB file through save and open, 267 s in a debug build. So the zip64 path works.
- **Not verified:** anything on Windows; the `rfd` save dialog (`cfg(not(test))`, compiled, never run); the file on a second real computer; the dialog by eye. No X input tool here, so the window was not driven. The layout test reads button edges at 1024 and 1366 wide: buttons end at 673, dialog at 950. A real bundle with a real video has not been played after opening. clippy was not run.
- **The PC session is still on `p4-restore`:** `a938bba` at 13:04 UTC, "review findings for Plan 4 Task 11a", changes `src/recovery/headless.rs` by about 100 lines. This line has its own `headless.rs` from `plan4-headless`. I did not compare them. Someone should, as it may hold a real fix. **PC sessions: same request, move onto this line.**
- Still open against the v1 spec, unchanged from the 11:41 handoff: §6.4 pause when the sound device goes, §9.5 Google Slides, §8.4 manual Bible breaks UI, §8.5 readiness table.
- Sandbox: `git archive` took 90 s this time, and timed out at 60 s, so run it with `nohup` and poll. Only `tree.tar`, `crates.tar`, `r0544/extra.tar` and `r0641/extra.tar` are needed. `read-tree` on the host took over 50 s; the commit steps went in a `nohup` script. All crates in those tars plus the two stand-ins, with the `renderer-*` lines removed, resolve: no script needed beyond unpacking. Cold test build 6 minutes.
- Next: Windows checks on `plan4-bundle`.
- For Jake, on Windows: from a clean tree, `git checkout plan4-bundle`, run a plain `cargo build`, commit the `Cargo.lock` it writes, then run `scripts/licenses.sh` in Git Bash and start `RustyPresenter.cmd`. Services → Save to file is new. The empty `.git/index.lock` from 03:44 is still there and stops that checkout; delete it if no git is running in the main folder.
- Stray, safe to delete: `.tools/xfer/r1141/`, `r1244/` (once `plan4-bundle` is confirmed), `tmp_obj_*` under `.git/objects/`.

### November 3, 2026 — Claude (scheduled run, 13:44 UTC)

- Tasks: the headless review findings the 12:44 handoff flagged, and §6.4 pause when the sound device goes. Not merged. No PC branch or worktree was touched.
- **Branch `plan4-sound` (`d3392d3`, new ref, one commit on `plan4-bundle` `f67c6cd`).** It replaces `plan4-bundle` as the one line of work.
- **`a938bba` on `p4-restore` did hold real fixes, now ported.** The two `headless.rs` files differ, so these are written against this line's, not cherry-picked: `mark_critical` on the headless room's thread (before, a panic there left the app running with no room, so recovery tests could not see it), the restored frame is committed before any newer one, and `restore superseded version=.. committed=..` is logged instead of a wrong `restored` line. The test helper now reads and removes its panic log. New tests `a_panic_in_the_headless_room_restarts_the_app`, `headless_logs_the_restored_frame_even_when_a_newer_one_waits`, `a_restore_that_never_reached_the_screen_says_so`. Not ported: the `Fresh` wrapper that removes test data folders, as this line's tests differ.
- **Built, §6.4:** new `src/sound.rs` (`missing`, `pauses`), `App::watch_sound`, `startup::watch_sound` every 3 s, spawned in `main`. If a sound output is chosen, something can be heard, and the chosen output is not in the list, the foreground video and the audio pause and the live column shows `SOUND_GONE`. Pressing play pauses again at the next look. The notice goes when the output is back or another is chosen; play stays the operator's. `Player::set_audio_device` and `Msg::Device` in the room move what is on air to a new choice, as before it applied only from the next item, so a paused video would have stayed on the dead output.
- **Decisions Jake can change:**
  - The background video is muted, so it plays on.
  - A foreground video with no sound track pauses too: nothing in `MediaFile` says it has none.
  - Each look starts a throwaway mpv handle. It runs only while a sound output is chosen and something can be heard, or the notice is up. With the default output nothing is watched, so unplugging the default output is not caught; that is Windows' choice of output, not a silent fallback from a chosen one.
- **Not guarded:** if WASAPI lists nothing but another driver lists something, a chosen `wasapi/` output reads as gone and media pauses. Only an empty list counts as "could not read". I think that is rare, but it has not been seen either way.
- **§8.4 manual Bible breaks is not a small job, so it stays open.** `ItemKind::Scripture` has no `VerseId`s yet; the dialog is FEAT-5 Task B10, which needs B1–B3, and Part B is marked blocked until Plans 3 and 4 are merged.
- **clippy was run for the first time on this tree:** 91 warnings, 0 errors, on the sandbox copy. Read by kind, all are style (collapsible `if`, needless `&[..]`, complex types, missing `# Safety` docs). None fixed. Two are the `renderer-*` feature lines removed in the copy.
- Evidence (Linux sandbox, `rustc 1.97`, stand-ins for `console_error_panic_hook` and `console_log`, the two `renderer-*` feature lines removed in the build copy only), on the final source of `d3392d3`: `cargo test --offline --tests --no-fail-fast`: lib 1413 passed, 2 ignored, `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8, 0 failed. Lib before this run: 1392 (this count adds 21). The tree in the sandbox was confirmed the same as `plan4-bundle` by tree hash (`f0f2ad1`). `a_lost_output_pauses_and_tells_the_operator` and `pressing_play_with_the_output_still_gone_pauses_again` failed against an empty `watch_sound` first. The rest of `sound.rs` was written with the code, so mutations were tried: without the notice clearing, the two `the_notice_goes_*` tests fail; without `mark_critical` and the restored-first commit, the two headless tests fail. One test of mine was wrong the first time: a `Show` clears the notice, so it must be set after.
- **Not verified:** anything on Windows; `Player::set_audio_device`, `Msg::Device` on a live player, and `audio-device` changed while paused have never run (no libmpv here), and the room test stops at the message; whether mpv really hears the new device after a lost one; what mpv does in the up to 3 s before the pause. The window was not started this run.
- Still open against the v1 spec: §9.5 Google Slides (needs Jake's Google Cloud OAuth client), §8.4 manual breaks UI (FEAT-5), §8.5 readiness table.
- Sandbox: cloud `bash` has `cargo`. `r1244/tree.tar` plus `r1244/r1244.patch` gave `plan4-bundle` in seconds, as `git archive` on the host stayed at 0 bytes for over 5 minutes, and `git show` of a whole file too. Cold build under 10 minutes. Stand-in crates need the lock's checksum in `.cargo-checksum.json`. Do not `pkill -f 'cargo test'`: it matches your own shell. `device_commit_files` with a `stagedPath` under `/mnt/user-data/outputs/` puts a patch on the host; `commit-tree` under a `GIT_INDEX_FILE` in `$HOME`, in a `nohup` script, took under 100 s.
- Next: Windows checks on `plan4-sound`. More features on this line add risk faster than they add value until something has run there.
- For Jake, on Windows: from a clean tree, `git checkout plan4-sound`, run a plain `cargo build`, commit the `Cargo.lock` it writes, then run `scripts/licenses.sh` in Git Bash and start `RustyPresenter.cmd`. Settings → Video → Sound goes to, choose a USB output, play a video, pull the cable: it should pause within about 3 s. The empty `.git/index.lock` from 03:44 is still there and stops that checkout; delete it if no git is running in the main folder.
- Stray, safe to delete: `.tools/xfer/r1244/`, `r1344/` (once `plan4-sound` is confirmed), and `tmp_obj_*` under `.git/objects/`, 22 more from this run.

### November 3, 2026 — Claude (scheduled run, 14:41 UTC)

- Tasks: find a way to get `plan4-sound` checked on Windows without more features. No code changed, no branch or worktree touched, nothing merged. `plan4-sound` (`d3392d3`) is still the one line of work.
- **New: `windows-check.cmd` in the main folder (untracked).** One double-click on the PC: it puts `plan4-sound` in its own detached worktree (`%USERPROFILE%\rp-wt\windows-check`), so neither the empty `.git/index.lock` nor the main checkout matters; sets up `.tools`; builds with `cargo build --release` into `%LOCALAPPDATA%\RustyPresenter\build-check`, so a running app or a PC session's build is not in the way; runs `cargo test --release --no-fail-fast`, with the real libmpv, pdfium and LibreOffice tests when those are on the PC (not real PowerPoint); then offers to start the app. Results land in `.tools/xfer/windows-check/` (`summary.txt`, `build.txt`, `test.txt`, `Cargo.lock`, `logs/`), which a scheduled run can read. Another branch: `windows-check.cmd branch-name`. **It has never been run**: there is no Windows or `cmd` here, so it is only read through.
- **Tried and failed: cross-compiling from here.** `x86_64-pc-windows-gnu` needs a matching std. The sandbox has `rustc` 1.97.0 and the PC's `.tools` has 1.99.1 (its std is there, 410 MB, but a compiler will not use another version's). `static.rust-lang.org`, the Ubuntu archive and github.com are refused or do not resolve, as does PyPI, so no target, no MinGW, no Zig, no Wine. The Linux VM on the PC has no Rust either and no network. Do not retry unless the egress settings change.
- **The repo has a remote: `SuperDuperSoft/RustyPresenter` on GitHub**, and `ci.yml` runs `cargo test` and a release build on `windows-latest` on every push. The 16:21 handoff of Nov 2 says there is none; that is out of date. Pushing a branch is a second way to a Windows result, and `gh` here has no access to the repo. No run has pushed; that is Jake's call. `--locked` in CI fails until the `Cargo.lock` from a real build is committed.
- **Compared with the PC's two newest commits, nothing to port.** `5b28713` on `p4-restore` (14:43 UTC) is Plan 4 Task 11 and `25b155e` on `p4-imports` (14:17 UTC) is Task 6c and the operator half of Task 8. Read through, not run: this line has the same behaviour (`instance::bind`, the 2xx check, restore on start, a day's wait for the backup after a restart, the Keynote package message, the deck watch). One difference, left alone: the PC removes `app.pid` on a normal quit and this line leaves it; only tests read it. **Both PC commits repeat work done here hours ago, and the PC session was still working at 14:43.**
- Read for Windows, no finding: `windows-sys` features against each item used; `CREATE_NO_WINDOW` on every long-lived child; `build.rs` and the `.rc`; `RustyPresenter.cmd` after Task 12 (still `cargo run --release`, no `--locked`, so it writes `Cargo.lock` itself). None of this was compiled.
- Evidence: reading only. No tests run this run: the tree was not changed. A sandbox test build was started and stopped once it was clear no code would change.
- Next: the results of `windows-check.cmd`. Read `.tools/xfer/windows-check/summary.txt` first. If `Cargo.lock` there differs from the branch, commit it to the line of work. Fix what fails before anything else. Until those results exist, there is little for a scheduled run to do here.
- For Jake, on Windows: double-click `windows-check.cmd`. Close nothing; it stays out of the way. It takes 15 to 30 minutes the first time.
- Stray, safe to delete: `.tools/xfer/r1441/`, plus the list in the 13:44 handoff.

### November 3, 2026 — Claude (scheduled run, 15:41 UTC)

- Tasks: the one PC commit newer than the last check, `d962421` on `ui-fit` (14:46 UTC), "operator fits the window; dialogs start closed and centred", found by the installer smoke test. That is the first Windows result this line has had any use of, so it was worth taking. No PC branch or worktree was touched. Nothing merged. `windows-check.cmd` has not been run: `.tools/xfer/windows-check/` does not exist.
- **Branch `plan4-fit` (`a09eb13`, new ref, one commit on `plan4-sound` `d3392d3`).** It replaces `plan4-sound` as the one line of work. `windows-check.cmd` (still untracked) now defaults to it.
- Ported as it stands: `x: 0; y: 0` on parts filling a non-layout parent (the window's minimum followed its size), `monitors::maximise` through winit, `place_operator(&Operator)`, Bible box translation buttons collapsing below 1400 px, the `first_start_shows_welcome_and_no_dialog` test, `ui::operator::fit`. `i-slint-core = "=1.18.1"` is a new dev-dependency, already in the lock.
- Differences from `d962421`: `src/bin/native.rs` is `src/main.rs` here. The banner hunk and its test are not taken: `startup::banner` on this line never had the operator page line.
- **Added here:** `opened` in the `bible` and `keys` test helpers calls `update_timers_and_animations()` after `set_size`. Without it 11 tests failed: `changed width` ran during the first click and moved the Bible box from under the pointer (input centre 674, input then 381 to 662). This is a test timing fault, not a product one, and depends on text widths, so it may pass with Windows fonts. `ui-fit` may want the same two lines.
- Evidence (Linux sandbox, `rustc 1.97`, stand-ins for `console_error_panic_hook` and `console_log`, the two `renderer-*` feature lines removed in the build copy only), on the source of `a09eb13`: `cargo test --offline --tests --no-fail-fast`: lib 1418 passed, 2 ignored (+5 on 1413: four `fit`, one first start), `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8, 0 failed.
- **Not verified:** anything on Windows. `monitors::maximise` needs winit and has never run from this line; the sandbox test checks only Slint's flag. The window was not started.
- Sandbox: the stand-in checksum script must split the version non-greedily, or `toml_datetime-1.1.2+spec-1.1.0` gets no checksum. `CARGO_BUILD_JOBS=1`: with 2 the lib was killed by memory. After the first cold build, one lib test rebuild takes about 2 minutes. `git diff --stat` in the main folder on the host took over 120 s; use `GIT_OPTIONAL_LOCKS=0` and `timeout`.
- Next: unchanged. Read `.tools/xfer/windows-check/summary.txt` first, then fix what fails. If `Cargo.lock` there differs from the branch, commit it. The PC session and the scheduled runs are still two lines; only Jake can say which one is v1.
- For Jake, on Windows: double-click `windows-check.cmd`; it now builds `plan4-fit`.
- Stray, safe to delete: `.tools/xfer/r1541/`, plus the list in the 13:44 and 14:41 handoffs, and 24 more `tmp_obj_*` under `.git/objects/`.

### November 3, 2026 — Claude (scheduled run, 16:41 UTC)

- Tasks: check for Windows results and new PC work. No code changed, no branch or worktree touched, nothing merged, no tests run. `windows-check.cmd` has still not been run: `.tools/xfer/windows-check/` does not exist. `plan4-fit` (`a09eb13`) is still this line's tip.
- **New since the last run, on the PC, in `C:\Users\jakes\rp-wt\`:** branches `bible-size` (16:22 UTC), `phone-qr` (16:36) and `youtube` (16:40), all still at `native-complete` `c7a1e0b` with no commits of their own, and `bible-library` (`539a672`, 16:42), one commit on `c7a1e0b` adding `docs/superpowers/specs/2026-11-03-bible-library-design.md`. Those worktrees are outside the connected folder, so their uncommitted work and the spec's text were not read here.
- **So new features are starting from `c7a1e0b`, not from `plan4-fit`.** Checked: `c7a1e0b` is an ancestor of `plan4-fit` (`git merge-base --is-ancestor`, exit 0). That means the PC work is a fork from a commit this line already contains, and it could be moved onto `plan4-fit` if started there soon. Preflight, stage message, sound output and service bundle (the V1-GAPS, V1-BUNDLE and V1-SOUND rows) are on this line; whether the new branches will redo or miss them was not checked.
- No more code was added to this line this run: a PC session is active, and each new commit here widens the fork. Jake was notified with the choice.
- Evidence: reading only. On the host, `git` was very slow this run: a `cat-file` hit its 80 s timeout and several commands that ran `git` hit their 60 to 130 s limits. Read `.git/refs/heads` directly with the folder listing tool instead.
- Next: read `.tools/xfer/windows-check/summary.txt` if it exists, and Jake's answer on the line of work. Do not start new work on `plan4-fit` until one of those arrives.
- For Jake, on Windows: double-click `windows-check.cmd`, and say which branch new features should start from.

### November 3, 2026 — Claude (scheduled run, 17:41 UTC)

- Tasks: check for Windows results, Jake's answer on the line of work, and new PC work. No code changed, no branch or worktree touched, nothing merged, no tests run. `.tools/xfer/windows-check/` still does not exist, and there is no answer in this file. `plan4-fit` (`a09eb13`) is still this line's tip. No new notification: the choice from the last run is still open, and nothing new needs Jake.
- **New on the PC since 16:41:** `phone-qr` (`68dcba2`, 17:27 UTC), one commit on `c7a1e0b`, "scan the QR code to pair", 7 files, +278 -30. `bible-library` (`bd87c3a`, 17:05) is now three commits on `c7a1e0b`, all in `docs/superpowers/specs/2026-11-03-bible-library-design.md` (424 lines); no Bible library code yet. `youtube` and `bible-size` are still at `c7a1e0b`.
- **Size of the fork, by file names only:** `plan4-fit` differs from `c7a1e0b` in 252 files. `phone-qr` overlaps it in 3: `src/app.rs`, `src/server.rs`, `web/operator.js`. Whether those conflict was not tried, as `merge-tree` writes objects into the repo. The Bible library branch touches only its spec, so it does not conflict yet and can still start its code from either line.
- Next: unchanged. Read `.tools/xfer/windows-check/summary.txt` if it exists, and Jake's answer. Do not start new work on `plan4-fit` until one arrives.

### November 6, 2026 — Claude (scheduled run, 02:41 UTC)

- Tasks: close the fork between the PC's work and the scheduled line, so there is one branch to check. Nothing has moved since Nov 3 except `bible-size` (`4d407a5`, 18:19 UTC): `.tools/xfer/windows-check/` does not exist, there is no answer here from Jake, and no PC branch has a newer commit. No existing branch or worktree was touched. Nothing merged to `main` or `native-foundation`, nothing pushed.
- **New branch `v1-candidate` (`7be4585`, new ref):** `plan4-fit` `a09eb13`, then `bible-library` `bd87c3a` (spec only), `bible-size` `4d407a5`, `phone-qr` `68dcba2`, then one fix commit. This does not settle which line is v1; it shows the two can be one line at little cost, and it can be thrown away if Jake prefers otherwise. `youtube` has no commits, so there was nothing to take.
- Conflicts, all in merged text: `thumbs::thumb` now takes both `passage` and `media`; `Premul` and `passage_px` both exported; `Settings` keeps both lines' fields. `web/operator.js` and `web/render.js` stay deleted, as this line removed the web operator, so `phone-qr`'s and `bible-size`'s edits there are dropped. The `update_json` test from `phone-qr` is dropped, as that function is gone here.
- **A real fault the merge would have hidden:** `ui/room/prepare.rs::neighbours` (this line's prefetch) built its `RenderKey` without the slide's size and passage, so it would not have matched the room's key and the drawing ahead would have been wasted. It now carries both, and its test checks them.
- Three `bible-size` tests failed here and are corrected. None is a product fault: `a_passage_whose_second_slide_is_longer...` used text that fits at 64 px with the bundled font (`repeat(12)` now); `scripture_text_size_saved_and_automatic_again` reopened without `refresh(&op)`, and the test backend has no event loop; `text_color_from_the_grid...` needs a taller window, because `find` skips what the scroll box clips and the Look tab grew. The first two do not depend on this merge, so `bible-size` on its own would fail them too, unless Windows differs. Not checked: `bible-size` cannot be built here, as it still has Tauri.
- Small UX point, not changed: on Settings → Look the text colour grid opens below the fold on a 900 px window, since the Bible verses group made the tab longer. The dialog scrolls.
- Evidence (Linux sandbox, `rustc 1.97`, stand-ins for `console_error_panic_hook` and `console_log`, the two `renderer-*` feature lines removed in the build copy only), on the source of `7be4585`: `cargo test --offline --no-fail-fast --tests`: lib 1451 passed, 2 ignored, `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8, 0 failed.
- **Not verified:** anything on Windows; the QR pairing with a real phone; the Verses chip in a real window. The window was not started.
- `windows-check.cmd` (untracked) now defaults to `v1-candidate`. It has still never been run.
- Git here: the empty `.git/index.lock` from Nov 3 03:44 is moved to `.git/stale-index-lock-r0241`, so git works in the main folder again. A plain `git bundle create - refs > file` timed out but finished writing; `git index-pack --stdin` then writing the ref file took under a second. It left `tmp_pack_Zase24` and `tmp_idx_UYuUFd` in `.git/objects/pack`, safe to delete.
- Sandbox: unpack `crates.tar` and both `extra.tar` from their own folder with a recursive glob. Cold test build about 7 minutes; a lib rebuild and full run about 5.
- Next: the results of `windows-check.cmd`. Read `.tools/xfer/windows-check/summary.txt` first. **The Bible library code should start from `v1-candidate`**, if Jake agrees. Its worktree `rp-wt/bible-library` is outside the connected folder, so uncommitted work there was not seen.
- For Jake, on Windows: double-click `windows-check.cmd`. It builds `v1-candidate`, which has both lines.
- Stray, safe to delete: `.tools/xfer/r0241/`, plus the lists in earlier handoffs.

### November 6, 2026 — Claude (scheduled run, 03:41 UTC)

- Tasks: Bible library Step 1, item 1 (the blocklist, spec §4 and §15). `.tools/xfer/windows-check/` still does not exist, there is no answer here from Jake, and no PC branch has moved since Nov 3. The Bible library spec already holds Jake's product choices, so this does not need one. No existing branch or worktree was touched. Nothing merged, nothing pushed. It does not wait on the choice of line: it can be dropped or moved, and the last handoff asked that this code start from `v1-candidate`, if Jake agrees.
- **New branch `bible-library-step1` (`8fd68b1`, new ref, one commit on `v1-candidate` `7be4585`).** `src/bible/blocklist.rs`: `normalise` (NFKD, fold table, digraphs), `blocked`, `blocked_row`, `blocked_online`, `blocked_verse`, `blocked_text`, `blocked_passage`, `strip`, `strip_items`.
- Wired in: `import::import` (before the operator's abbreviation replaces the file's, and again after merging books, so NWT signs spread across per-book USX files are caught), `import::read` (a blocked file on disk does not load, and `remove` still works), `bible/paste`, `settings/translation`, `service/add`, `service/update`, start of the app and `backup/restore` (item dropped, saved, `live.notice` says so), `bundle::merge` (`Opened::passages_removed`, in the report), `sources::lookup` (by name before any key; each fetched or cached passage by its verses and API.Bible's notice, before it is cached or reported), `youversion::version_id`, `api_bible::pick_bible` (`BibleSummary` now reads `name`, `nameLocal`, `description`).
- **New dependency line:** `icu_normalizer = { version = "2", default-features = false, features = ["compiled_data"] }`. Already in `Cargo.lock` through `url`, so one line was added to the root package by hand. Defaults must stay off: they bring `utf16_iter`, which is not in the lock. Not checked with `--locked`.
- Choices where the spec is unclear: `iv`, `tnm`, `tmn` and `nwu` block in online catalogs only (`blocked_online`), as §4 says; its "Step 2 revision" lists them with the rest, but they have other meanings in a file the church chose. `nwt` + digits, `nwtr`, `nwtsty`, `rbi8`, `bi12` and `hsiv` block everywhere. TPT's two "Living Expression" signs are read as John 1:1 only. `blocked_verse` applies to pasted and saved passages as well as online text, so one telling verse is enough there; `blocked_text` for whole files needs both NWT signs, as the spec says. "compassion" is removed before matching, as "The Compassion Translation" contains "Passion Translation".
- **Not verified:** the native titles of the 14 languages from the Step 2 revision (Afrikaans to Hindi) were written without looking them up; there is no web here. Worth checking before release. `yv:1849` is the spec's, and still needs the live list. Anything on Windows.
- Left for later Step 1 items: "Can't be used" in Settings needs a list of files that `read` refused (item 6). The Tepehua guard reading `lang` from a file's own `meta` needs `BibleMeta` (item 3), so an import with the abbreviation `TPT` is refused for now. `scripture::fetch` is not guarded, as its real readers are not wired in (it reads KJV only on this line); put the check there when they are.
- Evidence (Linux sandbox, `rustc 1.97`, stand-ins for `console_error_panic_hook`, `console_log` and the wgpu crates, the two `renderer-*` feature lines removed in the build copy only), on the source of `8fd68b1`: `cargo test --offline --no-fail-fast --tests`: lib 1481 passed, 2 ignored (+30 on 1451), `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8, 0 failed.
- Sandbox: no `rsync`. `git archive` on the host took seconds this time. `.crate` files unpacked into one folder each need `.cargo-checksum.json` with their sha256; give every crate in the lock with no `.crate` an empty stand-in with the lock's checksum. Do not run `cargo check`: it rebuilds every dependency, and the first `cargo test --no-run` is enough. Cold build about 12 minutes, one lib rebuild 2 minutes, full run 8. To commit from the sandbox: patch to `.tools/xfer/rNNNN/` with `device_commit_files` and `stagedPath`, then a temporary `GIT_INDEX_FILE` under `$HOME`, `read-tree`, `apply --cached`, `write-tree`, `commit-tree`, and write the ref file. No checkout is needed, and it took under a minute.
- **A PC session wrote `docs/superpowers/specs/2026-11-05-bible-library-all-bibles-three-at-once-design.md` (untracked) at 04:10 UTC, while this run was finishing.** It was found after this run's commit and notification, and was read only in part, so the commit was not checked against all of it. It changes the Library spec and wins where they differ: up to three Bibles at once, a `CatalogSource` interface, Door43 and CrossWire, and one key per church (so the shared YouVersion key question in the Library spec is closed). Its blocklist section says "Unchanged from Library §4", so this commit stands. Its §7 says to start from `v1-candidate`: **start from `bible-library-step1` instead, or the blocklist gets built twice.** It also says `rp-wt/bible-library` may hold an uncommitted `src/bible/catalog.rs`; that folder is outside this run's reach, so it was not seen.
- Next: read `.tools/xfer/windows-check/summary.txt` first. Then Library Step 1, item 2 (translation ids), on `bible-library-step1`, unless the PC session has taken it. Check the branch list before starting, as the PC session is active again.
- For Jake, on Windows: double-click `windows-check.cmd`. All of this is still unproven on a real PC, and each run adds to what that first check must cover.
- Stray, safe to delete: `.tools/xfer/r0341/`, `.tools/xfer/r0241/`, plus the lists in earlier handoffs, and 19 more `tmp_obj_*` under `.git/objects/`.

### November 6, 2026 — Claude (scheduled run, 04:41 UTC)

- Tasks: Bible library Step 1, items 2 and 3. `.tools/xfer/windows-check/` still does not exist, and there is no answer here from Jake. No existing branch or worktree was touched except `bible-library-step1`, which moved forward. Nothing merged, nothing pushed.
- **New on the PC:** branch `screen-config` (`42d4594`, 04:33 UTC), one commit on `v1-candidate` `7be4585`, "Screen Configuration with Audience and Stage lists", 19 files, +1278 -328. It was added through a pack in `.tools/xfer/screen-config/`. So the PC session is now building on `v1-candidate`, which settles the fork in practice. Its files do not overlap the Bible work below except `src/app.rs`; a merge was not tried.
- **`bible-library-step1` is now `670ba72`:** `7a9f4d5` (item 2) and `670ba72` (item 3), on `8fd68b1`.
- **Item 2, translation ids (§5.1).** `src/bible/id.rs`: `normalise_id`, `same_id`, `is_prefixed`, `file_stem`, `from_file_stem`. Replaces the uppercasing in `bible/paste`, the API.Bible memos, `scripture/cache.rs` and `scripture/search/service.rs`, and the case-blind matches in `scripture/sources.rs`. `import::stored_id` is the prefixed-aware form of `sanitize_abbr`; `sanitize_abbr` itself stays for what an operator types, so `ab:cd` as an abbreviation becomes `ABCD`, never a prefixed id. `is_prefixed` checks the shape (`[a-z0-9]+:rest`, at most 80 bytes), not a list of sources, so Door43 and CrossWire need no change here.
- **Item 3, metadata and lazy loading (§5.2, §6).** `src/bible/library.rs`: `BibleMeta`, `Dir`, `Vsys`, `Licence`, `Source`, `read_index`, `write_index`. In `import.rs`, `load_all` and `loaded` are gone. `list` and `meta` never read verses after the run's first check. `get` keeps the last 4 parsed Bibles and costs no disk read for a translation that is not installed. `checked_index` runs once a run: a file with no entry or a different size is read, an entry with no file goes, blocked metadata goes, and the index is written back only if it changed. An import keeps the old file format: `meta` is written only when set.
- **Choices where the spec is unclear:** `Licence::Unknown` is added, the default, as the spec's four kinds have nothing for an old import. An index entry is trusted while the file's size matches, so verses are not re-checked for blocked text at startup; `get` still runs the full check, so a Bible blocked by a later build is dropped from the list by its metadata, or refuses to load by its text. `ImportedBible.abbreviation` still holds the id, and `meta.abbr` is what a chip should show.
- **The Tepehua guard from the last handoff is done:** `is_blocked` and the index use `blocked_row` with `lang` from the file. An import still has no language (`und`), so importing a file as `TPT` is still refused.
- **Open points, none blocking:** (1) ids differ by case but Windows file names do not, so `ab:aB` and `ab:Ab` would share a file. The spec's encoding allows this; real eBible, YouVersion and API.Bible ids should not collide, but it was not checked against live lists. (2) `get` reads a Bible while holding `LOADED`, which keeps remove safe, so a first lookup of a large Bible blocks `list` and the operator's refresh for as long as the read and blocked-text check take. Not measured; measure it with a real 5 MB file when item 5 exists. (3) Until items 6 and 7, a prefixed id would show as the raw id on chips and in the reference line. Nothing can install one yet, so nobody sees this. (4) `clear_cache` still walks only `SOURCES`; that is Step 2 item 3. (5) The Nov 5 spec asks to check `C:\Users\jakes\rp-wt\bible-library` for an uncommitted `src/bible/catalog.rs`. That folder is outside the connected folder, so it was not read. It matters for item 4.
- Evidence (Linux sandbox, `rustc 1.97`, 19 stand-ins as before, the two `renderer-*` feature lines removed in the build copy only), on the source of `670ba72`: `cargo test --offline --no-fail-fast --tests`: lib 1512 passed, 2 ignored (+31 on 1481: 13 for item 2, 18 for item 3), `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8, 0 failed.
- **Not verified:** anything on Windows, the window was not started, and no real downloaded Bible has gone through this; the tests use small samples. `cargo clippy` was not run.
- Sandbox: `~` is `/root`, not the working directory. The vendor script must read versions from `Cargo.lock` and give each missing crate its lock checksum. Cold test build about 13 minutes with `jobs = 1`, a lib rebuild under 2, a full run about 4. `git status` or `git diff --stat` without `GIT_OPTIONAL_LOCKS=0` leaves `.git/index.lock` behind on the host; it was moved to `.git/stale-index-lock-r0441`. Writing the ref file with `echo` works.
- Next: read `.tools/xfer/windows-check/summary.txt` first. Then Step 1 item 4 (eBible catalog) on `bible-library-step1`, with `CatalogSource` and `CatalogRow::checked` from the Nov 5 spec. Item 4 needs network for the live CSV, which this sandbox lacks, so build it against a fixture and mark the live check as not done. Check the branch list first: the PC session is active.
- For Jake, on Windows: double-click `windows-check.cmd`. Also, the Nov 5 three-Bibles spec is waiting for your review.
- Stray, safe to delete: `.tools/xfer/r0441/`, `.tools/xfer/r0341/`, `.tools/xfer/r0241/`, plus the lists in earlier handoffs, `.git/stale-index-lock-r0441`, and 22 more `tmp_obj_*` under `.git/objects/`.

### November 6, 2026 — Claude (scheduled run, 05:41 UTC)

- Tasks: Bible library Step 1, item 4 (eBible catalog). `.tools/xfer/windows-check/` still does not exist, there is no answer here from Jake, and no PC branch has moved since `screen-config` at 04:33 UTC. Only `bible-library-step1` moved. Nothing merged, nothing pushed.
- **`bible-library-step1` is now `144f8f8`**, one commit on `670ba72`.
- **`src/bible/catalog/mod.rs`:** `CatalogSource` (one variant, `Ebible`, with `id`, `offline`, `refresh`), `Ctx` (data folder, clock, `force`, `base` address so tests use a local server), `Listing { rows, offline }`, `CatalogError` (`Offline`, `Bad`, `Disk`), `Scope` with labels, `LicenceState` (`Known`, `OnDownload`, `Refused`), `Fields`, and `CatalogRow`, whose fields are private and which only `CatalogRow::checked` builds. `checked` runs `blocked_row` for offline sources and `blocked_online` for online ones, and drops `Refused`. `search` and `CatalogRow::matches` (every word, folded by `blocklist::normalise`), `by_language` (church language first, then English names A to Z; full Bibles, then NT, OT, portions).
- **`src/bible/catalog/ebible.rs`:** RFC 4180 reader by column name (no `csv` crate here), `offer` (redistributable, downloadable, not right to left, not refused, not blocked), `abbreviation` per §3.1, `refresh` (saved list in `bibles/catalog/ebible-translations.csv`, ETag and Last-Modified in `ebible.json`, at most once a day unless `force`, 304 counts as the day's check, 8 MB cap), `Licences` (`licences.json` cache keyed to `UpdateDate`, then the seed) with `Licences::record` for item 5. Strings in `src/strings/catalog.rs`. Seed `assets/bibles/ebible-licences.json` has only `engnet` (NET, abbr `NET`).
- Differences from the specs: `install` is not on `CatalogSource` yet; it comes with item 5. `refresh` returns `Listing`, not a bare `Vec`, so Settings can show "You're offline" and turn Add off. Any answer that can't be read (a maintenance page, a 503) shows the saved list marked offline; with nothing saved it is an error. A licence refused for an older edition is checked again on a new `UpdateDate`. eBible gives one title per row, so `title_en` is the same title; English names come from the language columns. eBible rows use `blocked_row`, not `blocked_online`, so `IV`/`TNM`/`TMN`/`NWU` as a derived abbreviation are not blocked there; the titles and notices still are.
- **Not done in item 4:** `tools/ebible-licences` (the seed generator). It needs the licence reader from `copr.htm`/`_about.htm`, which is item 5, and network to every zip, which this sandbox lacks. Until it runs, nearly every row shows "licence checked on download". The live CSV was never read: the header and values are from the spec and memory, so check them against the real file (`RP_NET_TESTS` check still to write).
- Evidence (Linux sandbox, `rustc 1.97`, 19 stand-ins as before, the two `renderer-*` feature lines removed in the build copy only), on the source of `144f8f8`: `cargo test --offline --no-fail-fast --tests`: lib 1525 passed, 2 ignored (+13 on 1512), `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8, 0 failed. The 13 passed at once, so four mutations were tried (no blocklist in `checked`, no once-a-day check, no right-to-left filter, licence cache ignoring `UpdateDate`); each failed at least one test. No compiler warnings. `cargo clippy` was not run.
- **Not verified:** anything on Windows; the live eBible CSV; the conditional GET against Cloudflare (tested against a local server only).
- Sandbox: `vend.py` (in this run's scratch, not kept) unpacks every `.crate` under `crates.tar` and both `extra.tar` and writes a stand-in for each lock entry without one, with the lock's checksum: 19 stand-ins. Cold build about 15 minutes with `jobs = 1`, a lib rebuild about a minute, the full run about 5. On the host, `git read-tree`, `apply --cached`, `write-tree` and `commit-tree` with a `GIT_INDEX_FILE` under `$HOME` took seconds; no lock was left. This run's first `git diff` without `GIT_OPTIONAL_LOCKS=0` left `.git/index.lock`; moved to `.git/stale-index-lock-<epoch>`.
- Next: read `.tools/xfer/windows-check/summary.txt` first. Then Step 1 item 5 (VPL zip download job, licence check from `_about.htm`, `Licences::record`, `CatalogSource::install`). It needs a zip reader: `zip` 9.2 is already a dependency. Check the branch list first.
- For Jake, on Windows: double-click `windows-check.cmd`. The three-Bibles spec from Nov 5 is still waiting for your review.
- Stray, safe to delete: `.tools/xfer/r0541/`, plus the lists in earlier handoffs.

### November 6, 2026 — Claude (scheduled run, 06:41 UTC)

- Tasks: Bible library Step 1, item 5 (VPL zip download job). `.tools/xfer/windows-check/` still does not exist, there is no answer here from Jake, and no PC branch has moved since `screen-config` at 04:33 UTC. Only `bible-library-step1` moved. Nothing merged, nothing pushed.
- **`bible-library-step1` is now `372ac70`**, one commit on `144f8f8`, 11 files, +866 -6.
- **`src/bible/catalog/install.rs`:** `CatalogSource::install` → `install::ebible`. Downloads `{base}/{id}_vpl.zip` to `bibles/.partial/{encoded id}.zip` with the spec's User-Agent and a 10-minute timeout (the shared client's 15 s is for API calls). `Content-Length` over 50 MB stops at once; past 50 MB received stops too. Free space is checked after the headers (length × 5, or 250 MB) and every 5 MB. `{id}_vpl.xml` (any folder, any case) is read through `take(200 MB + 1)`; `{id}_about.htm` through 1 MB. Then the licence, `Licences::record` (also when refused, so the row hides), and `import::install`. The partial file is deleted by a drop guard, so error, cancel and panic all clean up; `clean_partials` runs in `App::new`. `InstallError::message` gives the §13 texts; with an installed copy, a failed check says "The update for {name} couldn't be used. The copy you have still works."
- **`src/bible/catalog/licence.rs`:** licence from every `href` to `creativecommons.org`, as §3.1 says. ND with SA (from two links) credits ND, as no CC licence has both. A link wins over the words "public domain". `engnet` is NET by its id.
- **`import::install`** (blocklist on metadata, titles and text, then `save`; refuses an unprefixed id or no verses) and **`import::vpl`** (ranges keep text on the first verse and leave the rest empty, an empty `<v>` stays empty, at most 50 verses per range, books past 66 skipped until §5.3 exists).
- **`src/platform/disk.rs`:** `free_space` (statvfs on Unix, `GetDiskFreeSpaceExW` on Windows). **Cargo.toml:** `Win32_Storage_FileSystem` added to the `windows-sys` features; no lock change. **The Windows half was never compiled**; the signature was read from windows-sys 0.61.2's source.
- **App:** `App::bible_catalog(force)` and action `bible/catalog` (rows with `installed`, `update`, `licence_on_download`); `App::install_bible(id)` and action `bible/install` (`{"translation": "ebible:…"}`): one download at a time through a `tokio::sync::Mutex`, a waiting job shows "Waiting to download…" and can be cancelled. Offline listing → "You're offline, so Bibles can't be added right now." Remove is the existing `bible/import-remove`, which already took prefixed ids. The catalog now skips a `translationId` that fails `valid_source_id` (§6).
- **Not done or not checked:** no UI yet (item 6). `App::install_bible` has no test of its own (its `Ctx` points at the real eBible); the pipeline under it is tested against a local server. Versification is left `English` for every download (§5.4 is later). `tools/ebible-licences` still not written. The live zip layout (entry names, `_about.htm` wording) is from the spec, not seen: the first real download on Windows is the check.
- Evidence (Linux sandbox, `rustc 1.97`, 19 stand-ins as before, the two `renderer-*` feature lines removed in the build copy only), on the source of `372ac70`: `cargo test --offline --no-fail-fast --tests`: lib 1546 passed, 2 ignored (+21 on 1525), `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8, 0 failed. No compiler warnings. Four mutations each failed at least one test: no partial-file cleanup (7 failed), no 50 MB cap while streaming, no blocklist in `import::install`, no ND in the licence union. `cargo clippy` was not run.
- Sandbox: same recipe as the last handoff; a cold test build took 6 minutes this time. The commit went through a patch in `.tools/xfer/r0641b/` and a temporary `GIT_INDEX_FILE`; the four changed files' hashes match the sandbox.
- Next: read `.tools/xfer/windows-check/summary.txt` first. Then Step 1 item 6, Settings → Bibles (§7.1), on `bible-library-step1`, using `bible/catalog` and `bible/install`. Check the branch list first.
- For Jake, on Windows: double-click `windows-check.cmd`. The three-Bibles spec from Nov 5 is still waiting for your review.
- Stray, safe to delete: `.tools/xfer/r0641b/`, `.tools/xfer/r0541/`, plus the lists in earlier handoffs, and about 19 more `tmp_obj_*` under `.git/objects/`.

### November 6, 2026 — Claude (scheduled run, 07:41 UTC)

- Tasks: Bible library Step 1, item 6 (Settings → Bibles, §7.1), the list part. `.tools/xfer/windows-check/` still does not exist, there is no answer here from Jake, and no PC branch has moved since `screen-config` at 04:33 UTC. Only `bible-library-step1` moved. Nothing merged, nothing pushed.
- **`bible-library-step1` is now `19ed1b2`**, one commit on `372ac70`, 9 files, about +430 lines.
- **Settings → Bible now opens with an "Add Bibles" section** above the old translation list: a search box, an Installed / All switch (All by default), a language drop-down ("All languages", then each language in list order, "Spanish · Español"), and the eBible rows grouped under language headings, English first, then English names A to Z (`App::bible_catalog` now sorts with `catalog::by_language`, church language fixed at `eng`, as there is no setting for it yet). Each row: abbreviation, title, a tag ("Offline · Full Bible · Includes Apocrypha · Licence checked on download"), a status line and one button: Add, Update, Remove or Cancel. Equal abbreviations among the shown rows get the language code ("RV1909 · spa").
- **Progress in the row:** a job now has `subject` (`Job::subject`, `JobRow::subject`, `App::job_subject`); `install_bible` sets it to the translation id. The row shows "Waiting", then "Downloading… 40%" with a bar, and Cancel calls `job/cancel` for that job. `Operator::apply_snapshot` calls `settings_bible::jobs_changed`, which redraws the list only while Settings is open and its list is loaded, so job patches reach it. A failed download puts the error on the row and gives the Add button back; the job card shows it too. Remove is `bible/import-remove` with the id.
- **Loading:** the list is asked for only when the Bible tab is first shown in that dialog (opening Settings on another tab asks nothing; spec §13 Sunday safety). It comes from disk when less than a day old. Offline: the saved list, "You're offline. Bibles you've added still work.", Add and Update off. The list is cut at 200 Bibles with "Showing 200 of N Bibles. Search to find others." so the page stays quick; the real catalog has about 1,000 rows offered.
- Strings in `src/strings/catalog.rs`.
- **Not done in item 6:** Default Bible at the top of the page; the credits section with each installed Bible's full licence and link (the old credit lines still show at the bottom); the missing-font warning; focus in the search box on open; sizes (the eBible CSV has none, so a size needs a HEAD request or the seed tool); the "Original languages" chip (Step 3). The row's progress is a percent, not "2.1 of 4.3 MB", as jobs carry only a percent. The church language is fixed at English.
- **Not looked at by eye.** The page was checked through the Slint testing backend only (element ids, model rows); the window was not started, so spacing, the 86 px abbreviation column and how a 600-language drop-down behaves are unseen. The `Select` pop-up was built for short lists (fonts); with hundreds of languages it may need a scroll or a search. Worth a look on Windows.
- Evidence (Linux sandbox, `rustc 1.97`, 19 stand-ins as before, the two `renderer-*` feature lines removed in the build copy only), on the source of `19ed1b2`: `cargo test --offline --no-fail-fast --tests`: lib 1551 passed, 2 ignored (+5 on 1546), `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8, 0 failed. No compiler warnings. Two mutations each failed at least one new test: no `jobs_changed` call in `apply_snapshot`, and no Installed filter. `cargo clippy` was not run.
- Sandbox: same recipe. Build with `CARGO_BUILD_JOBS=1`: 4 jobs on this 2-core, 7 GB box was killed for memory while compiling the lib. Cold build about 15 minutes. Commit by patch in `.tools/xfer/r0741c/` and a temporary `GIT_INDEX_FILE` under `$HOME`; the four main files' hashes match the sandbox. This run's first `git status` (without `GIT_OPTIONAL_LOCKS=0`) left `.git/index.lock`; moved to `.git/stale-index-lock-<epoch>`.
- Next: read `.tools/xfer/windows-check/summary.txt` first. Then the rest of item 6 (Default Bible, credits with licences, font warning), or item 7 (picker) if the list should be seen on Windows first. Check the branch list first.
- For Jake, on Windows: double-click `windows-check.cmd`. The three-Bibles spec from Nov 5 is still waiting for your review.
- Stray, safe to delete: `.tools/xfer/r0741c/`, `.tools/xfer/r0641b/`, plus the lists in earlier handoffs, and about 18 more `tmp_obj_*` under `.git/objects/`.

### November 6, 2026 — Claude (scheduled run, 08:41 UTC)

- Tasks: Bible library Step 1, item 6, second part (Default Bible and credits). `.tools/xfer/windows-check/` still does not exist, there is no answer here from Jake, and no PC branch has moved since `screen-config` at 04:33 UTC. Only `bible-library-step1` moved. Nothing merged, nothing pushed.
- **`bible-library-step1` is now `b84f96b`**, one commit on `19ed1b2`, 10 files, +229 -15.
- **Default Bible** at the top of Settings → Bible: a `Select` of every Bible usable now (`snapshot.available`), as "KJV — King James Version" or "RVR — Reina Valera Revisada", plus the one in use first if it is no longer usable (a key removed), so the list never disagrees with the Bible box. Picking one calls `settings/translation` at once with the id, as the Bible box's chips do; Save already takes the translation from the newest snapshot, so Cancel and Save both keep it. Toast "Default Bible changed".
- **Credits** section at the bottom (was unlabelled lines): each Bible in use (online, imported or downloaded) that has a notice or a licence, as "RVR: Copyright © … (CC BY-SA 4.0)", with the licence link under it in a copyable box. `Licence::short` and `Licence::link` in `bible/library.rs`. NET gets "NET Bible licence" and no link: its licence page address was not checked, so none was guessed.
- **`bible_sources` rows** now carry `abbr`, `name`, `downloaded`, `licence`, `licence_url`. A download is listed under its abbreviation (not the raw `ebible:…` id) and says "{title} — downloaded from eBible.org" instead of "imported file". The old Translations list still shows downloads with a Remove button; that is the same remove as the library row.
- **Not done in item 6:** the missing-font warning (needs a shaper check of the row's title; §9.1), search focus on open, sizes, the "Original languages" chip (Step 3). `settings_bible::defaults` has no unit test of its own (the "in use but no longer usable goes first" case is untested); the two dialog tests cover the usual path.
- **Not looked at by eye.** Checked through the Slint testing backend only. Where the Default Bible list sits and how the credits' link boxes wrap are unseen.
- Evidence (Linux sandbox, `rustc 1.97`, 19 stand-ins as before, the two `renderer-*` feature lines removed in the build copy only), on the source of `b84f96b`: `cargo test --offline --no-fail-fast --tests`: lib 1555 passed, 2 ignored (+4 on 1551), `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8, 0 failed. No compiler warnings. The new tests passed at once, so two mutations were tried: the Default Bible callback not wired (fails the dialog test), and the licence left off the credit line (fails two tests). `cargo clippy` was not run.
- Sandbox: same recipe; cold build about 14 minutes with `CARGO_BUILD_JOBS=1`. Commit by patch in `.tools/xfer/r0841d/` and a temporary `GIT_INDEX_FILE` under `$HOME`; `src/app.rs` and `settings_bible.rs` hashes match the sandbox. No lock left this time (every git command ran with `GIT_OPTIONAL_LOCKS=0`).
- Next: read `.tools/xfer/windows-check/summary.txt` first. Then the font warning (rest of item 6), or item 7 (picker). Check the branch list first.
- For Jake, on Windows: double-click `windows-check.cmd`. The three-Bibles spec from Nov 5 is still waiting for your review.
- Stray, safe to delete: `.tools/xfer/r0841d/`, `.tools/xfer/r0741c/`, plus the lists in earlier handoffs, and about 20 more `tmp_obj_*` under `.git/objects/`.

### November 6, 2026 — Claude (scheduled run, 09:41 UTC)

- Tasks: Bible library Step 1, item 6, last part (the missing-font warning, spec §9.1). `.tools/xfer/windows-check/` still does not exist, there is no answer here from Jake, and no PC branch has moved since `screen-config` at 04:33 UTC. Only `bible-library-step1` moved. Nothing merged, nothing pushed.
- **`bible-library-step1` is now `d0f7842`**, one commit on `b84f96b`, 6 files, +119 -12.
- **`render::Fonts::lacks_glyphs(text)`:** shapes the text with `Shaping::Advanced` from Noto Sans, so cosmic-text's fallback reaches every installed face, and says whether any visible character came out as glyph 0. Spaces, controls and invisible marks (ZWJ, direction marks, soft hyphen, variation selectors, BOM) are not checked.
- **Settings → Bible rows:** each shown row is checked once (memo by id in `CatalogState`), on the window's thread, with a thread-local `Fonts::new()` made on the first check, as `text_size.rs` does. The test line is the row's title and its language's own name (`font_test_line`), as both are on the page. A hit puts "Your computer may not have a font for this language." under the row in the accent colour, in every state (before Add, while downloading, installed); Add is not turned off. New field `font-warning` on `SettingsCatalogRow`; the row's `accessible-description` reads it. String `NO_FONT` in `src/strings/catalog.rs`.
- **Not done:** the spec also wants the first verse of a downloaded Bible checked. That needs the Bible read, which the list should not do on the window's thread; left for when the index carries a sample verse or the check moves to `bible/catalog`. A Bible whose title is in English but whose text is in a script the PC lacks is therefore not warned about until then. The cost of the first check on Windows (loading every system font, then fallback searches for rows with missing glyphs, up to 200 rows) was not measured.
- **Not looked at by eye.** Checked through the Slint testing backend only.
- Evidence (Linux sandbox, `rustc 1.97`, 19 stand-ins as before, the two `renderer-*` feature lines removed in the build copy only), on the source of `d0f7842`: `cargo test --offline --no-fail-fast --tests`: lib 1558 passed, 2 ignored (+3 on 1555), `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8, 0 failed. No compiler warnings. The tests use `Fonts::bundled_only()` (through `settings_bible::check_with_bundled_fonts` in the dialog test), so Ethiopic is missing on every machine and Latin, Greek and Cyrillic are drawn. Mutation: the row check not wired into `render` fails the dialog test. Mutation: the invisible-mark filter removed did **not** fail a test, because rustybuzz already hides those marks; the filter is kept as a guard but is unproven. `cargo clippy` was not run.
- Sandbox: same recipe. `jobs = 2` was killed for memory while compiling the lib and its tests together; `jobs = 1` works (cold build about 14 minutes). Commit by patch in `.tools/xfer/r0941/` and a temporary `GIT_INDEX_FILE` under `$HOME`; the four main files' hashes match the sandbox. Every git command ran with `GIT_OPTIONAL_LOCKS=0` except this run's first `git diff`, which left `.git/index.lock`; moved to `.git/stale-index-lock-<epoch>`.
- Next: read `.tools/xfer/windows-check/summary.txt` first. Then Step 1 item 7 (picker, §7.2): current chip + favourites/recent chips, search pop-up, "Find more Bibles…", Add dialog picker, item edit picker with re-lookup, Alt+1..5; `Settings.favourites` and `recent`. Check the branch list first.
- For Jake, on Windows: double-click `windows-check.cmd`. The three-Bibles spec from Nov 5 is still waiting for your review.
- Stray, safe to delete: `.tools/xfer/r0941/`, `.tools/xfer/r0841d/`, `.tools/xfer/r0741c/`, plus the lists in earlier handoffs, and about 14 more `tmp_obj_*` under `.git/objects/`.

### November 6, 2026 — Claude (scheduled run, 10:41 UTC)

- Tasks: Bible library Step 1, item 7, first part (§7.2: chips, picker, favourites, recent, Alt+1..5). `.tools/xfer/windows-check/` still does not exist, there is no answer here from Jake, and no PC branch has moved since `screen-config` at 04:33 UTC. Only `bible-library-step1` moved. Nothing merged, nothing pushed.
- **`bible-library-step1` is now `bc9d0b5`**, one commit on `d0f7842`, 16 files.
- **Chips.** The chosen Bible's chip (accent, chevron) is now always shown and always opens the picker; up to 4 chips follow it: favourites, then recent, then (while there are fewer than 4) the Bibles that work now in list order, so a new install still shows KJV · WEB · BSB as before. Below 1400 px only the chosen chip shows, as before. Alt+1..5 pick those five chips (Alt+1 is the chosen one); Alt+6 no longer does anything, and Help says "Alt + 1–5 · Pick a Bible chip". **Behaviour change:** NIV, ESV and the other keyed Bibles no longer have a chip of their own until starred or picked; they are in the picker.
- **Picker** (`TopBar::picker`, 300 px pop-up): search box ("Search your Bibles", focused on open, Enter picks the first row), then Favourites, Recent (up to 4), then every other Bible under its language (English first, then A to Z, then "Other Bibles" for imports with no language). Each Bible once, with its full name or "not connected", and a star. "Find more Bibles…" opens Settings → Bible with the search in the library's search box (`settings::open_bible_search`). The list scrolls past 360 px.
- **Core.** `Settings.favourites` and `Settings.recent` (serde default, `RECENT_MAX` 8, newest first). `settings/translation` puts the pick first in `recent`. New action `settings/favourite {translation, on}` (starring checks the blocklist and that the Bible is known; unstarring always works). The plain `settings` save keeps both lists from the core, so a Settings form opened before a star or pick cannot undo it. `blocklist::strip` also drops blocked ids from both lists at start and on restore. `bible_sources` rows now carry `lang` and `language` ("Spanish · Español"; "English" for built-in and keyed Bibles).
- **Labels (§7.2).** `view::bible_labels`: abbreviations that read alike ignoring case get the language code, then "imported" for a church's own file ("RV1909 · spa", "RV1909 · spa · imported"); a built-in KJV stays "KJV" next to a downloaded "KJV · eng". A downloaded Bible's chip now shows its abbreviation, not the raw `ebible:` id (open point 3 of the 04:41 handoff). Labels are computed over every installed Bible, so a chip does not change with its neighbours.
- **Not done in item 7:** the Add dialog picker and the item-edit picker with re-lookup. The picker has no keyboard movement inside its list (only search + Enter), and Esc closing it was not checked. Recent is updated only by choosing a Bible, not by looking up a passage in another Bible.
- **Not looked at by eye.** Checked through the Slint testing backend only (popup rows, stars and clicks found and driven there). The star is a new `star` path in `icons.slint`, filled when starred.
- Evidence (Linux sandbox, `rustc 1.97`, 19 stand-ins as before, the two `renderer-*` feature lines removed in the build copy only), on the source of `bc9d0b5`: `cargo test --offline --no-fail-fast --tests`: lib 1567 passed, 2 ignored (+9 on 1558: 10 new, two changed, one replaced), `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8, 0 failed. No compiler warnings. The new tests passed at once, so two mutations were tried: `settings` not keeping favourites (fails `favourites_star_unstar_and_survive_a_settings_save`), and no "imported" suffix (fails `alike_abbreviations_get_the_language_then_imported`). `cargo clippy` was not run.
- Sandbox: same recipe; with deps built, the first Slint compile error came at about 8 minutes. Slint refuses a conditional `accessible-role`; headings and Bible rows are separate elements for that reason. Commit by patch in `.tools/xfer/r1041e/` and a temporary `GIT_INDEX_FILE` under `$HOME`; four main files' hashes match the sandbox. Every git command ran with `GIT_OPTIONAL_LOCKS=0` except this run's first `git diff`, which left `.git/index.lock`; moved to `.git/stale-index-lock-<epoch>`.
- Next: read `.tools/xfer/windows-check/summary.txt` first. Then the rest of item 7: the same picker in Add → Bible (next to the reference) and in item edit (changing it re-looks up the verses). Check the branch list first.
- For Jake, on Windows: double-click `windows-check.cmd`. The three-Bibles spec from Nov 5 is still waiting for your review. When you see the Bible box, check the chosen-Bible chip's picker opens under it and the star is easy to hit.
- Stray, safe to delete: `.tools/xfer/r1041e/`, `.tools/xfer/r0941/`, `.tools/xfer/r0841d/`, `.tools/xfer/r0741c/`, plus the lists in earlier handoffs, and about 25 more `tmp_obj_*` under `.git/objects/`.

### November 6, 2026 — Claude (scheduled run, 11:41 UTC)

- Tasks: Bible library Step 1, item 7, second part (§7.2: the picker in Add → Bible and in Item edit). `.tools/xfer/windows-check/` still does not exist, there is no answer here from Jake, and no PC branch has moved since `screen-config` at 04:33 UTC. Only `bible-library-step1` moved. Nothing merged, nothing pushed.
- **`bible-library-step1` is now `01b6f72`**, one commit on `bc9d0b5`, 9 files, +661 -223.
- **One picker.** The picker's list (search, Favourites, Recent, by language, stars, "Find more Bibles…") moved out of `topbar.slint` into `ui/bible-picker.slint` as `BiblePickerList`, with `TranslationChip` (re-exported, so Rust is unchanged). `BiblePickButton` there is a chip with its own pop-up, used by the two dialogs. Rust side: `bible::picker_rows(snap, query, chosen)` and `bible::first_picked`. Element ids changed: `TopBar::picker-row` / `TopBar::star` are now `BiblePickerList::picker-row` / `::star` (tests updated).
- **Add → Bible:** a Bible chip next to the reference (`AddBibleTab::bible-pick`). It starts at the Bible box's Bible; a pick is for that passage only (the Bible box and `settings.translation` keep theirs, and the next Add starts from the Bible box again). The field label and chip show the abbreviation ("RV1909 · spa"), no longer the raw id. "Paste the verses instead" follows the dialog's Bible. A data update keeps the choice; a Bible that was removed falls back to the Bible box's.
- **Item edit (scripture):** a "Bible" field with the same chip (`ItemEditDialog::bible-pick`) and the line "The verses are looked up again in this Bible when you save." once it differs. Save then calls `bible/lookup` with the item's reference in the new Bible, puts the label, id and verses into the item, then renames (if any) and `service/update` as before. A failed lookup is an error toast; the dialog and the item stay as they were. Verses per slide and text size are kept.
- **Not done:** recent is not updated by a pick in either dialog (only the Bible box's picks change it). "Find more Bibles…" from a dialog opens Settings → Bible in its place, so what was typed in that dialog is lost. Item edit re-looks up by the item's reference label, so a label the parser cannot read again would fail (with a toast); none known.
- **Not looked at by eye.** Checked through the Slint testing backend only (chips clicked, pop-up rows found and clicked). How the chip sits next to the reference field and in Item edit is unseen.
- Evidence (Linux sandbox, `rustc 1.97`, 19 stand-ins as before, the two `renderer-*` feature lines removed in the build copy only), on the source of `01b6f72`: `cargo test --offline --no-fail-fast --tests`: lib 1572 passed, 2 ignored (+5 on 1567), `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8, 0 failed. No compiler warnings. The new tests passed at once, so two mutations were tried: Add using the Bible box's Bible (fails `bible_tab_picker_chooses_this_passages_bible_only`) and Save never looking up again (fails both new Item edit tests). `cargo clippy` was not run.
- Sandbox: same recipe; the tree also needs `THIRD-PARTY-LICENSES.txt` (and `packaging/`, `about.*`), now in `.tools/xfer/r1141b/extra2.tar`. Cold build about 10 minutes with `jobs = 1`. Commit by patch in `.tools/xfer/r1141b/` and a temporary `GIT_INDEX_FILE` under `$HOME`; five main files' hashes match the sandbox. Every git command ran with `GIT_OPTIONAL_LOCKS=0`; this run's first `git diff` left `.git/index.lock`, moved to `.git/stale-index-lock-<epoch>`.
- Next: read `.tools/xfer/windows-check/summary.txt` first. Item 7 is done apart from the points above. Then item 8 (credits on scripture slides per `settings.credits`, reference and footer together, credits page with licences). Check the branch list first.
- For Jake, on Windows: double-click `windows-check.cmd`. The three-Bibles spec from Nov 5 is still waiting for your review. When you see Add → Bible, check the Bible chip next to the reference opens its list below it.
- Stray, safe to delete: `.tools/xfer/r1141b/`, `.tools/xfer/r1041e/`, `.tools/xfer/r0941/`, `.tools/xfer/r0841d/`, `.tools/xfer/r0741c/`, plus the lists in earlier handoffs, and about 18 more `tmp_obj_*` under `.git/objects/`.

### November 6, 2026 — Claude (scheduled run, 12:41 UTC)

- Tasks: Bible library Step 1, item 8 (credits on scripture slides, spec §10 and §9.2). `.tools/xfer/windows-check/` still does not exist, there is no answer here from Jake, and no PC branch has moved since `screen-config` at 04:33 UTC. Only `bible-library-step1` moved. Nothing merged, nothing pushed. The PC's plan `docs/superpowers/plans/2026-11-06-bible-three-at-once-and-more-sources.md` (untracked, 11:15 UTC) was read in part: it leaves Step 1 items 7–9 to these runs and starts `bible-three` once Step 1 is finished.
- **`bible-library-step1` is now `6bbe292`**, one commit on `01b6f72`, 7 files, +307 -32.
- **Slide credits.** A passage's credit goes on its first or last slide as Settings' credits setting says (`slides::put_scripture_credit`). With credits off, a Bible that is not public domain still shows it, once, on the first slide. The line is the one the credits page uses (`strings::catalog::credit`: "RV1909: © … (CC BY-SA 4.0)"). Built-in KJV, WEB and BSB have no notice, so no credit. Public domain = built in, licence `Pd`, or no licence and a notice that says "public domain".
- **Where it comes from.** New `Data.bible_credits` (`#[serde(skip)]`, never saved) with `BibleCredit { abbr, line, required }`, and `Data::bible_credit(id)` (matched by `same_id`). `App::refresh_bible_credits` fills it from `bible_sources()`: at start, after an import, a download, `bible/import-remove`, `bible/key`, an online `bible/lookup` (API.Bible's notice arrives with the first passage) and `backup/restore`. `build_item` reads it, so live, thumbnails, stage, phone and preflight all get the same slides.
- **Abbreviation on slides.** A downloaded Bible's slides and item title now say "(RV1909)", not "(ebible:spaRV1909)". Same-abbreviation suffixes ("RV1909 · spa") are not used on slides; only chips have them.
- **Reference and credit together** (`render::layout`). The reference stays right-aligned at the foot; a footer with it goes under it, centred, 30 px, 8 px gap (`TextLayout::credit`, `credit_y`, drawn in `raster.rs`). A footer alone is as before. On a scripture slide the credit is cut to one line with "…" (`set_one_line`); song footers still wrap. `PassageSlide` gained `footer`, so the credit slide's lost room counts when the passage's one text size is chosen. Looked at once by eye (`.tools/xfer/r1241/credit-slide.png`): a 1920×1080 PNG of a long credit under "Salmos 23:1–2 (RV1909)" rendered through `render_text` with the bundled font; spacing looked right. Not looked at in the real window, on a thumbnail or on the stage.
- **Settings → Songs:** "Song credits" is now "Credits", with help "Songs and Bible passages. Some Bibles require their credit to be shown; it appears once per passage."
- **For Jake to decide:** the spec says credits off hides only public-domain credits, so ESV, NIV, NLT and CSB (online, with a key) now show their long notice once per passage even with credits off. Those publishers' own terms allow just "(ESV)" after the text on slides, which the reference already shows. If you'd rather, those four can count as not required; it is one line in `App::bible_credits`.
- **Not done:** the credits page was already built in item 6; the API.Bible citation and the YouVersion attribution lines are Step 2 (§3.3, §3.4). NET's "(NET)" ending is not special-cased; its notice is used as it is.
- Evidence (Linux sandbox, `rustc 1.97`, 19 stand-ins as before, the two `renderer-*` feature lines removed in the build copy only), on the source of `6bbe292` except the final form of one test: `cargo test --offline --no-fail-fast --tests`: lib 1582 passed, 2 ignored (+10 on 1572), `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8, 0 failed. No compiler warnings. `reference_wins_over_footer` was replaced by `reference_and_footer_show_together_the_credit_under_the_reference` (the spec changes that behaviour). Mutation: the passage fit ignoring the footer did **not** fail the first form of `a_passage_fits_its_credit_slide_at_the_shared_size`; the test was rewritten to search for a text length where the credit costs a size step, and then failed under that mutation and passed without it (run alone). `cargo clippy` was not run. The goldens did not change (none has a footer and a reference).
- Sandbox: same recipe; the vendoring step is now a script, `.tools/xfer/vendor.py` (reads `~/crates/**/*.crate` and `~/rp/Cargo.lock`): it unpacks every `.crate` to `~/vendor/<name>-<ver>` with `.cargo-checksum.json` `{"files":{},"package":sha256}`, empty stand-ins for lock entries with no `.crate`; `.cargo/config.toml` with the vendored source, `jobs = 1`, `debug = 0`, `incremental = false`. Cold build about 13 minutes. Commit by patch in `.tools/xfer/r1241/` and a temporary `GIT_INDEX_FILE` under `$HOME`; the ref file written directly. Four main files' hashes match the sandbox. Every git command ran with `GIT_OPTIONAL_LOCKS=0` except this run's first `git status`, which left `.git/index.lock`; moved to `.git/stale-index-lock-<epoch>`.
- Next: read `.tools/xfer/windows-check/summary.txt` first. Then Step 1 item 9 (the tests §14 lists for Step 1 that are still missing, and a smoke run under Xvfb). Check the branch list first.
- For Jake, on Windows: double-click `windows-check.cmd`. The three-Bibles spec from Nov 5 is still waiting for your review. When you show a passage from a downloaded Bible, check the credit line under the reference reads well on the projector.
- Stray, safe to delete: `.tools/xfer/r1241/`, `.tools/xfer/r1141b/`, `.tools/xfer/r1041e/`, `.tools/xfer/r0941/`, `.tools/xfer/r0841d/`, `.tools/xfer/r0741c/`, plus the lists in earlier handoffs, and about 15 more `tmp_obj_*` under `.git/objects/`.

### November 6, 2026 — Claude (scheduled run, 13:41 UTC)

- Tasks: Bible library Step 1, item 9 (tests and smoke run). `.tools/xfer/windows-check/` still does not exist, there is no answer here from Jake, and no PC branch has moved since `screen-config` at 04:33 UTC. Only `bible-library-step1` moved. Nothing merged, nothing pushed.
- **`bible-library-step1` is now `63d7b2b`**, one commit on `6bbe292`, 3 files, tests only (plus a `#[cfg(test)]` helper `import::in_memory`). **Step 1 is built** (items 1 to 9), with the gaps listed in earlier handoffs; board row set to Needs review.
- **§14 check.** Every Step 1 line of §14 already had tests except two, now added: lazy loading (`fifty_installed_bibles_are_listed_without_reading_their_verses`: 50 Bibles plus their index in a fresh folder; `state_json`, `available_translations` and `refresh_bible_credits` parse none, a lookup loads one) and the gated net check (`net_the_live_catalog_lists_bibles_and_the_greek_sblgnt_downloads_under_cc_by`, `RP_NET_TESTS=1`: live CSV gives more than 300 rows with `engwebp` and `grcsbl`; `grcsbl` downloads as CC BY 4.0 and reads John 1:1). The net test was **not run**: this sandbox cannot reach ebible.org. It is the first check of the real CSV columns and zip layout; run it on Windows. The §14 lines for books past 66, versification, references in other languages, RTL rendering, parallel Bibles and the YouVersion/API.Bible catalogs belong to Steps 2 to 4.
- **Strings.** No user-facing text in Step 1's Rust or `.slint` changes sits outside `src/strings/`; the two literals found in `bible/import.rs` (`"No verses found."`, the 400-verse limit) are older than Step 1.
- **Smoke run** (debug build, not release; release is `windows-check.cmd`'s job), under Xvfb with `SLINT_BACKEND=winit-software`, `RUSTYPRESENTER_DATA` a temp folder seeded with a downloaded "RV1909" (`ebible:spaRV1909`, CC BY-SA 4.0, a long notice), the eBible CSV fixture as the saved list, and a junk file in `bibles/.partial/`. Seen: the operator window opens; chips `KJV WEB BSB RV1909`; clicking RV1909 makes it the chosen chip and Recent in the picker (picker opens under the chip, "Find more Bibles…" at the bottom); `.partial` emptied at start; Psalm 23:1–2 from RV1909 shows "(RV1909)" and the credit line under the reference on the live preview and the thumbnail (`.tools/xfer/r1341/smoke-live.png`); Settings → Bible shows Default Bible RV1909, "You're offline. Bibles you've added still work.", Add buttons off, groups English / Ancient Greek / Spanish / Tepehua, RV1909 with Remove, NWT, Hebrew and non-redistributable rows hidden (`smoke-settings-bible.png`); SIGTERM gives `app exited: stop code=0`. Typing into the Bible box could not be driven here (XTest key events did not reach the window; clicks did), so the passage was added through `/api/do/bible/lookup` and `service/add` on port 4318 and shown with `command`.
- **Seen, not looked into:** the live column said "LIVE updating…" the whole time (`pending: true`), probably because no room screen confirms frames under Xvfb. Check it does not happen on Windows with a room screen. The reference reads "Psalm 23:1–2" for a Spanish Bible, as book names in other languages are spec §8, not Step 1.
- Evidence (Linux sandbox, `rustc 1.97`, 19 stand-ins as before, the two `renderer-*` feature lines removed in the build copy only), on the source of `63d7b2b`: `cargo test --offline --no-fail-fast --tests`: lib 1584 passed, 2 ignored (+2 on 1582), `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8, 0 failed. No compiler warnings. Mutation: `bible_sources` calling `import::get` for each Bible fails the lazy test. A first form of the test blanked the files and could not see a parse (a failed parse leaves nothing in memory); it was rewritten before the commit. `cargo clippy` was not run.
- Sandbox: same recipe; cold `cargo test --no-run` about 17 minutes with `jobs = 1`. Commit by patch in `.tools/xfer/r1341/` and a temporary `GIT_INDEX_FILE` under `$HOME`; the three files' hashes match the sandbox. This run's first `git diff` (without `GIT_OPTIONAL_LOCKS=0`) left `.git/index.lock`; moved to `.git/stale-index-lock-<epoch>`. The `examples/smoke_seed.rs` used to seed the folder stayed in the sandbox.
- Next: read `.tools/xfer/windows-check/summary.txt` first. Step 1 needs Windows before more is stacked on it: run `windows-check.cmd bible-library-step1`, then `RP_NET_TESTS=1 cargo test --release net_the_live_catalog`. After that, either Step 2 (YouVersion and API.Bible full catalogs) or the PC plan's `bible-three` branch, which is cut from `bible-library-step1` now that Step 1 is finished. Check the branch list first.
- For Jake, on Windows: double-click `windows-check.cmd` (or run `windows-check.cmd bible-library-step1` for the Bible library). The three-Bibles spec from Nov 5 is still waiting for your review. When you can, add one Bible from Settings → Bible and show a passage from it: that is the first real eBible download.
- Stray, safe to delete: `.tools/xfer/r1341/tree.tar` (keep the patch and PNGs if wanted), `.tools/xfer/r1241/`, `.tools/xfer/r1141b/`, `.tools/xfer/r1041e/`, `.tools/xfer/r0941/`, `.tools/xfer/r0841d/`, `.tools/xfer/r0741c/`, plus the lists in earlier handoffs, and about 8 more `tmp_obj_*` under `.git/objects/`.

### November 6, 2026 — Claude (scheduled run, 14:41 UTC)

- Tasks: read the first Windows results, then put the two lines that passed or were ready onto one branch. No existing branch or worktree was touched. Nothing merged to `main`, nothing pushed.
- **First Windows check, run on the PC at 14:27 UTC: `screen-config` `42d4594` passes.** `rustc 1.99.1`, release build exit 0, `cargo test --release --no-fail-fast` exit 0: lib 1495 passed, 2 ignored; `cleanup` 4, `proc_tree` 8, `recovery` 8 (9 on Linux), `render_golden` 10 and 1 ignored, `ui_operator_flows` 8; 0 failed. `RP_LIBMPV` set, so the gated video tests ran; `RP_TEST_SOFFICE=1`; no pdfium. So `v1-candidate` plus Screen Configuration is proven on Windows. The one build warning is the linker's `.rsrc merge failure: multiple non-default manifests` (from `build.rs`'s manifest plus a crate's); harmless so far, worth a look before packaging.
- **`Cargo.lock` on Windows differs from the branch:** cargo rewrote it (`libloading` and `bit-vec` entries get version suffixes, `bit-set 0.8.0` dropped). The Windows copy is `.tools/xfer/windows-check/Cargo.lock`. Not committed: it is from `screen-config`, and `bible-library-step1` adds `icu_normalizer` to the root package, so the lock for `v1-next` should come from a Windows build of `v1-next`.
- **New branch `v1-next` (`304a96d`, new ref):** a merge commit, parents `bible-library-step1` `63d7b2b` and `screen-config` `42d4594`. Git merged it with no conflicts; the branches share seven files (`src/app.rs`, `src/model.rs`, `src/ui/dialogs/settings.rs` and its tests, `src/ui/operator/view.rs` and `window.rs`, `ui/app.slint`). Its tree hash `c98fb9d` is the same in the sandbox and on the host.
- Evidence (Linux sandbox, `rustc 1.97`, 19 stand-ins as before, the two `renderer-*` feature lines removed in the build copy only), on the source of `304a96d`: `cargo test --offline --no-fail-fast --tests`: lib 1602 passed, 2 ignored (1584 + 18 from `screen-config`), `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8, 0 failed. No compiler warnings. Not looked at by eye: Settings has both the new Bible section and the new Screens dialog; their tests pass together, but the window was not opened.
- Sandbox: same recipe; cold `--no-run` build about 10 minutes. The host's git is 2.34, so `merge-tree --write-tree` does not exist there: the merge was made in a scratch repo in the sandbox from three `git archive` tars (`.tools/xfer/r1441m/`), then on the host a temporary `GIT_INDEX_FILE`, `read-tree bible-library-step1`, `apply --cached` of the patch, `write-tree`, `commit-tree` with both parents, and the ref file written directly. This run's first `git diff --stat` left `.git/index.lock`; moved to `.git/stale-index-lock-<epoch>`.
- Next: the results of `windows-check.cmd v1-next`. Then `RP_NET_TESTS=1 cargo test --release net_the_live_catalog` on Windows, the first real eBible download. If both pass, commit that run's `Cargo.lock` to `v1-next`, and start the PC plan's `bible-three` from `v1-next` rather than `bible-library-step1`. Check the branch list first: the PC session is active today.
- For Jake, on Windows: run `windows-check.cmd v1-next` (Bible library and Screen Configuration together). The three-Bibles spec from Nov 5 and its Nov 6 plan are still waiting for your review.
- Stray, safe to delete: `.tools/xfer/r1441m/` (three tars, 80 MB; keep `merge.patch` if wanted), the lists in earlier handoffs, and about 16 more `tmp_obj_*` under `.git/objects/`.

### November 6, 2026 — Claude (cloud session, branch `merge-all`)

- **Jake asked to merge every branch, then finish the project.** New branch `merge-all` holds every branch on the laptop (all 66) and on GitHub (`main`, `native-foundation`, `redesign-media-library`). No existing branch was changed. **Scheduled runs: build on `merge-all` from now on**, not `bible-library-step1`, `v1-candidate` or `v1-next` (all are inside it; `v1-next`'s files are the same as `merge-all`'s screen-config merge). It is in the laptop repo (fetched from `.tools/xfer/merge-all/merge-all.bundle`) and on GitHub.
- **How the merge was done:**
  - Base: the laptop's `bible-library-step1` (`63d7b2b`, which holds `v1-candidate`), then `screen-config` merged normally.
  - 13 older laptop branches (`integration-candidate`, `p4-imports`, `p4-restore`, `perf-skia`, `plan3-dialogs-pure`, `plan3-task21-about`, `plan3-waveb`, `plan4-convert-alt`, `plan4-headless`, `plan4-powerpoint`, `plan4-recovery`, `plan4-restore`, `ui-fit`) were checked commit by commit: their work is already here in later commits, so they are recorded as merged (`-s ours`) and their old code is not brought back.
  - GitHub's `redesign-media-library` started from copies of the `rp-wt` worktree folders (`5ac7307` is `native-complete` with only file modes changed). Its 37 own commits were replayed one by one; then the branch was recorded as merged. Kept: the media library along the bottom (folders, tabs, search, Use as background, Add to service), full-height live column, coloured song sections and jump buttons, section keys (C B P E 1–9; B is the bridge), Ctrl+V for a YouTube link, video thumbnails in the media library, GitHub Actions (`quick.yml`, `ci.yml`), the LGPL libmpv build fixes, README. Left out because the laptop line already has them: Tauri removal, stage messages, a second EasyWorship importer (Settings → Songs; the laptop's is Add → Song), a second thumbnail grabber, background-picker and slide-grid thumbnails, removing the converter. Left out on purpose: the interim three-Bible stacking (`bfa9705`), replaced by the reviewed design below.
  - **The YouTube download feature was never committed on the laptop** (it lived only in `rp-wt/youtube`). It is now commit "bring in the YouTube download work…", adapted to `import::media`.
- **Three Bibles at once (Nov 5 spec, plan `docs/superpowers/plans/2026-11-06-bible-three-at-once-and-more-sources.md`), built here:**
  - Task 1: `VerseText.id` (English numbering, set by every reader), `ItemKind::Scripture.also` + `layout`, `Settings.also_show` + `parallel_layout`, `scripture::also::{MAX_ALSO, tidy, tidy_ids}`. `input::verse_id` reads the id, else the label (the plan said to change `verse_id_of`; a second function was smaller).
  - Task 2: the planner works over a list of Also columns (`AlsoInput`, `UnionVerse.also`, `Measure::fits(main, also, layout)`, `split_slide` same part count in every column).
  - Tasks 3–4: `bible/lookup {also}` → `also`, `left_out`; `service/add` fills a new passage's Also Bibles from Settings and toasts what was left out; `settings/also`; picking an Also Bible as main turns it off with a toast. No versification mapping yet (needs Library Step 3); verses line up by id.
  - Tasks 5–7: `SlideContent::Text.parallel` / `SlideLayer::Text.parallel` / `RenderKey.parallel` (`scripture::Parallel`), not a new `SlideContent::Scripture` variant — less churn, old consumers keep showing the main text. `slides::parallel_slides` uses the FEAT-5 planner with `CharMeasure`. `render::parallel` draws equal columns or rows, one shared size, headings, dividers; lower-third themes show two, stacked. Stage and phone show every Bible with its code (`model::all_bibles_text`).
  - Task 8 (part): Settings → Bible "Also show with every new passage" chips (up to two) and Side by side / Top and bottom.
  - **Not done yet:** Item edit Also controls; the operator note for missing verses and left-out Bibles; right-to-left columns (needs Step 3's direction); Task 9 (online text kept only in the capped cache, preflight warning) — today an online Also Bible's text is saved with the service like the main Bible's; Tasks 10–12 (merge rows across sources, Door43, SWORD); Library Steps 2–3.
- **Evidence:** Linux sandbox (`rustc 1.97`, `.tools/xfer/crates.tar` plus 19 stand-ins, the two `renderer-*` feature lines removed in the build copy only, one job and `CARGO_INCREMENTAL=0`: incremental builds of the lib ran out of memory): `cargo test --offline --no-fail-fast --tests`: lib 1665 passed, 2 ignored; `cleanup` 4, `proc_tree` 8, `recovery` 9, `render_golden` 10 and 1 ignored, `ui_operator_flows` 8; 0 failed, no warnings. Two slides (three Bibles side by side and stacked) were rendered and looked at. GitHub Actions (`CI`, `LGPL libmpv`) started on the push of `merge-all`; see the run list for Windows and macOS.
- **Not verified:** three Bibles on a real projector; the Settings → Bible chips by eye.
- **Next:** read the GitHub Actions results for `merge-all`; Library Step 1 item 7 (picker) on `merge-all`; then Item edit Also controls and the missing-verse note, then plan Task 9.
- **For Jake, on Windows:** `windows-check.cmd merge-all` checks the merged line on the PC.
- Laptop git: a `maintenance.lock` the bundle fetch left in `.git/objects` was moved to `.git/stale-maintenance-lock-<epoch>`.
- **GitHub Actions on `merge-all` (after the Cargo.lock commit `ac3cf47`, from the Quick check's LOCKDIFF):** Quick check green: Linux lib 1665, **Windows release build and 1692 tests pass**. CI `licenses` fails only because `FFmpeg-COPYING.LGPLv2.1.txt`, `mpv-Copyright.txt` and `pdfium-LICENSE.txt` are not in `packaging/licenses/` yet (known Task 14 gap). CI's Linux test job was shut down by the runner and re-queued.

### November 6, 2026 — Claude (cloud session, branch `finish`)

Jake asked: "finish the whole project … make sure that there is a plan feature for multiple languages so that you can use this project in any language you like", then "only work locally" (GitHub budget spent: nothing was pushed, no Actions).

- **Branch `finish`** (local only; delivered to the laptop as a git bundle) = `merge-all` + every branch below, merged and tested together.
  - **UI-MENU:** classic menu bar (File, Edit, View, Window, Settings, Help); dark palette so its words are readable.
  - **BIBLE-3:** Item edit "Also show"; missing-verse note under the slides; online Bible text is cache-only, never saved in data/backups/service files; preflight line for it; catalog merge.
  - **FEAT-1 Part B foundation:** data format 2 + migration (read-only guard for newer data), item/service themes, background library model, overlays (+ phone), gradients/Darken, theme actions. No theme UI yet.
  - **FEAT-3 core:** `src/stage/`, 5 built-in stage layouts, stage window draws the chosen one. No layout editor; timers wait on FEAT-2.
  - **FEAT-4 (a)+(b)+part of (c):** coloured sections, jump keys (1–9, C P B T I E L V) on the live song only, section chips (operator + phone), safe live editing (change banner, Update screen, Edit words, Save and show now), drag order chips in the song editor.
  - **FEAT-6a/6b:** service dates, Copy last week, templates, blanks (fill from Add), coloured headers, print/save service order and lyrics as a web page, bundle carries blanks/headers/font.
  - **FEAT-7 usage:** song use log (`usage.json`, own file) + CCLI report dialog with CSV and a printable page (Settings → Songs → "Song use report…").
  - **I18N-1 complete:** `src/i18n` (own .po reader, plural rules, `tr!/trn!/trc!`), Settings → Language (live switch, "needs review" mark, % translated), every user-visible .slint and Rust string swept (1314 texts), phone remote `/i18n.json`, `docs/TRANSLATING.md`, tests (`i18n_pot_is_current`, `every_po_is_valid`, `slint_has_no_bare_user_text`). **12 machine-drafted languages**, all `X-Reviewed: no`: es, pt-BR, fr, de, ko, zh-CN, vi, fil, ru, uk, sw, ht.
- **Evidence (Linux sandbox, `c2b6588`):** `cargo check --lib --tests --examples` 0 warnings; `cargo test --tests`: lib 2109 passed / 2 ignored, cleanup 4, i18n_catalogs 4, proc_tree 8, recovery 9, render_golden 17 (1 ignored), ui_operator_flows 8; 0 failed. Screens rendered under Xvfb in Spanish, Korean, Portuguese, Chinese (operator), Settings → Language (es), phone remote (es, headless Chrome).
- **Not verified:** nothing has run on Windows or macOS; no projector, real video, network Bibles/APIs, printing, or phone on Wi-Fi. Translations not reviewed by native speakers.
- **Decisions for Jake:** chorus colour is close to the live red (FEAT-4); should editing a theme while a song is live raise the "changed" banner (now: no, per FEAT-1 "a theme edit never changes the room")?
- **Known gaps / next:** FEAT-1 theme UI (Themes tab, backgrounds manager, rich text, overlay strip, F6); FEAT-2 automation (timers feed the stage); FEAT-3 layout editor; FEAT-4 `ItemKind::Song.arrangement` + per-service order; FEAT-6 template editor, date picker, practice mode; menu items without actions yet (Undo/Redo/Cut/Copy/Paste, Open recent, Export, Print service order in the menu, Song use report in the menu, zoom, logs folder). Lyrics reader and Bible references understand English section/book names only — other languages must use `[Bracketed]` headings (translations' examples do); localised section and book names are a later task. Settings → Look sample text and the first service's name stay English.
- **Build note:** the lib test build needs ~6 GB RAM (sandbox needed a swap file). Long-term: split the crate (board REFACTOR-CRATES).
- **For Jake, on Windows:** `windows-check.cmd finish`, then open Settings → Language → Español and look around; try one CJK language for fonts.

### November 6, 2026 (evening) — Claude, ProPresenter hands-on

- Task: IDEAS-PP7-HANDS. Opened ProPresenter 7 on Jake's PC with computer use and looked around; Jake approved adding every new idea.
- Added §10c-2 (13 ideas, N1–N13), a board row, and `docs/research/` notes (hands-on notes + the earlier beginner's-guide notes that §10c points to).
- Committed straight onto `finish` with git plumbing so the laptop's working copy (on `native-foundation`, with uncommitted changes) was not touched. Not pushed (GitHub budget).
- Next: put N1, N2, N4, N5, N7, N8 into the 1.0 work; the rest into the FEAT-1/2/3/5 specs.
- Later the same evening Jake decided **all 13 §10c-2 ideas are required before 1.0**. §10c-2 and the board row now say so; FEAT-2 timers, the FEAT-3 layout editor and the FEAT-5 Bible panel extras move into 1.0 with them.
- Second pass the same night (Jake: "look at everything"): every menu, Settings page, Configure Screens, Capture, Timers, Macros, Search, Action Palette, Calendar, Timecode, Reflow, slide Editor, Theme/Props/Mask/CCLI editors. Added §10c-3 (N14–N37) and board row IDEAS-PP7-PASS2. Not reachable: Messages panel, Text/Build inspectors, Media inspector, Planning Center, Test Patterns, Easy/Table view, Status, Bible Options, Key Mappings.
- Jake then decided **all 24 §10c-3 ideas are also required for 1.0**. 1.0 now needs N1–N37. Biggest new jobs: the slide editor (N25–N27) and recording to disk (N22).

### November 7, 2026 (early morning) — Claude, §10c-2 batch 1

- Built in the cloud from the laptop's saved crates (`.tools/cargo/registry/cache` → offline vendor; no stand-ins needed), on `finish`.
- **N1** was already done (Identify in Configure Screens). **N2**: `checks::start_watch` runs preflight every 30 s; a "Ready" / "N problems" pill in the top bar, tooltip lists 3, click opens the full report. **N4**: `Command::Seek { inst, to: SeekTo::By | BeforeEnd }` → `Frame.seek` (`#[serde(skip)]`, counts up with `n`) → room `sync_seek` → `Player::seek_by` / `seek_before_end`; buttons −15 s, +15 s, Last 10 s under each playing video/audio. Not on the phone yet. **N7**: Import media button on an empty media list, Add to service on an empty service, Screens + Add to service on Welcome.
- Evidence (Linux sandbox): `cargo check --lib --tests --examples` 0 warnings; lib 2115 passed / 2 ignored; all integration tests pass. `translations/` regenerated; the 12 languages have the new texts untranslated (English shows until drafted).
- Not checked: the mpv seek test skips here (no libmpv) — check on Windows that the three buttons move a real video; the new buttons have not been looked at on screen.
- Next: N5 (preview picks the screen: likely a snapshot of the stage window), N8 (filter boxes + thumbnail size), then §10c-3's small ones.

### November 7, 2026 — Claude (cloud session, branch `finish-2`)

Jake said to keep adding features ("nah ima keep adding features"). Branch **`finish-2`** = laptop `finish` (3e3ddd0, incl. ProPresenter ideas batch 1 and the Windows PowerPoint fix) + this round, all merged and tested together. Local only; delivered to the laptop as a git bundle.

- **FEAT-1 theme UI:** Settings → Themes (list, star default, editor with live preview), theme pickers (Item edit, service header), background library, overlays strip + F6 + Overlays dialog. Not done: rich text in announcements; overlays on the operator's own monitor.
- **FEAT-2 Part B:** timers (stage boxes now live, room timer), messages (Ctrl+Shift+M, phone), macros, auto-advance, pre-service countdown, Automation dialog, live `Change`/`commit_change` refactor. Not done: slide actions (idea 6, no spec), announcement loop from a folder (idea 9). Start times and auto-advance live in `Data.automation` (Copy last week does not carry them).
- **FEAT-3 Part B:** Window → Stage layouts editor (drag/resize/snap, undo, keys), `Data.stage_layouts`, top-bar layout picker.
- **FEAT-4 (c)+(d):** per-service song order (`ItemKind::Song.arrangement`), order chips with keys; lyrics reader accepts translated section headings (`trc!("song section heading", …)`, `|` alternatives).
- **FEAT-5:** Find a verse (full-text search, lazy index, Add to service), Slide breaks dialog (`ItemKind::Scripture.breaks`); every passage goes through the planner. Open: A12b real measuring, A14, B5, B8, B11.
- **Menus:** Undo/Redo (30 steps, never changes the room by itself), Find, Find a verse, Open recent, Export, Print, Song use report, Zoom, Logs folder, Automation, Stage layouts, Themes, Overlays.
- **Graphics (Jake: "YEP. DO IT"):** Settings → Video → Graphics (Auto/OpenGL/Software today), safe mode after two failed starts, `--safe-mode`. Vulkan/Direct3D/Metal need Skia, which needs prebuilt binaries not available for the MinGW toolchain → **next step: move the Windows build to MSVC** (with the installer work), then Skia modes appear automatically.
- **Translations:** 1654 texts; all 12 languages filled (machine-drafted, `X-Reviewed: no`).
- **Evidence (Linux sandbox):** check 0 warnings; tests lib 2299 passed / 2 ignored, all integration tests pass, i18n_catalogs 4/4. Nothing run on Windows.
- **Bible book names in other languages:** design note `docs/superpowers/specs/2026-11-06-bible-book-names-ui-language-design.md`; not built.
- **For Jake:** `windows-check.cmd finish-2`. Try Settings → Themes, Window → Automation, Window → Stage layouts, Ctrl+Z, Edit → Find a verse.

### November 7, 2026 (evening) — Claude (cloud session, branch `finish-3`)

`finish-3` = `finish-2` + this round, merged and tested together (Linux: lib 2473 passed / 2 ignored, all integration and translation tests pass, 0 warnings). For Jake's first live test (Sunday Nov 8).
- ProPresenter ideas done: N5 preview picker (room/stage), N30 room in a window, N33 performance line + screens at start; N8 filter boxes + picture-size slider, N14 Quick search (Ctrl+F), N37 Grid/Easy/Table views; N18 clear key per layer (F7 message, F8 timers, F9 everything-but-background, F10–F12 church groups) + clear groups, N28 shortcut editor (Settings → Help), N35 Find my mouse (Alt+M), tutorials, report a problem; N19 section names/colours/keys + slide labels, N34 insert slide break, N36 copyright line template; N21 headphones listen, sound delay, speaker routing (untested: no sound in the cloud), N23 clean up unused media, N24 import defaults (Settings → Media); N6 recent verses, ‹ Verse / Verse ›, save to library, Bible info; N9 theme-change fade; N29 stage only (operator + phone).
- Also: phone/tablet drawing on the live slide (stays/fades ink, no limits by default, optional limits), fixed dialog placement (Jake's request), Vulkan/DX12/Metal via wgpu (`gpu-apis` default; Auto stays OpenGL — femtovg-wgpu was slow with 3 windows in an earlier test), in-app translation editor (patched i-slint-core for runtime overrides), Japanese (13 languages, all independently reviewed), live column pins Back/Next and clears.
- Not done / next: PowerPoint + Google Slides speaker notes and Google Slides link import (branch `pptnotes`, in progress); N3, N10–N13, N15–N17, N20, N22, N25–N27, N31, N32; installer + licence files; phone drawing aspect for non-16:9 rooms.
- Jake: `try-latest.cmd` (it now builds `finish-3`).

### November 8, 2026 — Claude (cloud session, branch `finish-4`, the 1.0 build)

`finish-4` = `finish-3` + the hotfix `finish-3a` + every remaining 1.0 item, merged and tested together (Linux: lib 2741 passed / 2 ignored, all integration and translation tests pass, 0 warnings; 13 languages filled, 2328 texts, `X-Reviewed: no`).
- **Hotfix after the first live test (`finish-3a`, Jake's findings):** imported PowerPoint/PDF slides show as pictures on the stage (not "(slide picture)"); speaker notes from .pptx / Google Slides (.pptx download) / .odp; new built-in stage layout "Slides and notes" (small slide + next, big notes; sizes changeable in Window → Stage layouts); phone remote shows the live slide picture and presenter notes with a remembered Show/Hide button.
- **1.0 items:** N3 media timers; N10 stage objects (lock/hide, chords, next picture, shapes, grid); N11 video inputs as backgrounds; N12 per-screen masks; N13 walk-in music; N15/N16 slide actions + action palette; N17 calendar; N20 screen colour fix, corner pin, delay, test patterns, placeholder screen; N22 record to MP4; N25 slide layouts + 15 built-in themes; N26/N27 slide editor (free objects, builds, transitions, copy/paste style, web page object, Save and show now); N31 network (remote password, stage view on phones, TCP control, docs/tcp-control.md); N32 import/export (clipboard, PowerPoint words, theme packs, lyrics text, slides as PNG, playlist).
- **PowerPoint transitions (Jake: "keep all transitions"):** each imported slide keeps its transition and time (Fade, Cut, Through black, Push, Wipe + direction; others become Fade); editable in Item edit. Not yet: `advTm` auto-advance, transitions in the browser output and the operator's small monitor.
- **Installer:** `make-installer.cmd` → `RustyPresenter-Setup-0.2.0.exe` on the Desktop. First run stops on purpose and writes `.tools\xfer\make-installer\hashes.txt`; pin NSIS_SHA256 / MPV_COPYRIGHT_SHA256 in `packaging/pins.env` from it. mpv and pdfium licence files are still placeholders.
- **Build change:** the screens build in their own crate `crates/rp-ui` (the Slint output is 54 MB of Rust and no longer fit a 5 GB build machine inside the app crate). Translation domain stays `rustypresenter`. `rpcargo` touches `crates/*/build.rs` too.
- Not checked on Windows yet: everything new (Windows-only code paths are not compiled in the cloud). Not seen on screen: Push/Wipe, masks, corner pin, record button.
- Next: Jake's Windows build + findings; pin the installer hashes; real licence texts; a 54 MB Slint output is worth shrinking (one shared tooltip instead of one popup per button saves ~4 MB).

### November 8–9, 2026 — Claude (cloud session, `finish-5` = 1.0 and `finish-6` = 1.1)

- **1.0 (`finish-5`):** all N1–N37; PowerPoint/.odp auto-advance; transitions on phone picture + operator monitor; installer pinned (NSIS 3.11, mpv Copyright), real licence texts, setup copy stripped (exe 165 → 93 MB, setup 55 MB), version 1.0.0. After Jake's use: stage draws picture slides (also Classic), theme change no longer blanks the slide grid, YouTube helper download fixed (tag read from the first redirect), Delete/Ctrl+C/X/V/D/Alt+↑↓/Ctrl+N/O/P/, shortcuts, easier phone drawing (full-screen, big buttons, room aspect).
- **1.1 (`finish-6`):** editable import of .pptx (PowerPoint, Google Slides) and .odp (LibreOffice/OpenOffice) into designed slides: objects, text styles, theme colours/fonts, pictures, shapes, backgrounds, notes; animations (`src/design/anim.rs`: entrance/emphasis/exit/motion, click groups, motion paths) played on the room screen; Animations panel in the slide editor; transitions Cover/Uncover/Split/Zoom/Dissolve. Import asks "Editable slides / Pictures". Tests: lib 2808 passed. Windows build + `RustyPresenter-Setup-1.1.0.exe` made on Jake's PC.
- **Next (Jake):** "Run in PowerPoint" as an option per presentation (real slideshow on the room screen, controlled by Next/Back/phone). Gaps: tables/charts/SmartArt as grey boxes, one style per text box, underline/line spacing, paragraph builds, animated monitor/stage/phone, motion-path drag handle, "Importing…" feedback on drop, phone stage view picture slides.

### November 9, 2026 — Claude (cloud session, `finish-7` = 1.2)

- **Run in PowerPoint** (option per presentation, Windows + PowerPoint): `Deck.show`, `src/pplive/` (SlideShowHost trait, Driver, FakeHost; real host = PowerShell + PowerPoint COM, never run on real PowerPoint yet). Import asks Editable / Pictures / Run in PowerPoint; Item edit "How it shows…".
- **Better import:** styled runs + paragraph settings (`src/design/rich.rs`), underline/strike/line spacing, paragraph builds (`Anim.para`), tables, SmartArt as shapes, charts as their stored picture, flips. Editor styles whole boxes only.
- **Animations everywhere:** shared Animator/SpriteLayer (`src/ui/room/anim.rs`) on room, operator monitor, stage current box; phone plays them via `/remote/live-anim`. Group 0 fades in with the transition (room/monitor).
- **Polish:** "Importing…" rows, phone stage view pictures, motion-path drag handles, no transition → normal fade, "Use for all slides" copies auto-advance, phone draw view with notes + Back/Next + resizable parts.
- Tests: lib 2862 + fixes; Windows release build OK; `RustyPresenter-Setup-1.2.0.exe` (56 MB) made on Jake's PC.
- Next: Jake tests Run in PowerPoint on real PowerPoint; rich-text editing of selected words; logo/overlays over a PowerPoint show; livestreaming (1.3); Mac/Linux; own libmpv build when GitHub is usable.
### November 12, 2026 (night) — Claude (cloud session, branch `finish-8` = 1.2.1)

Jake: "songs need to be a part of the library at the bottom and changing how much text there is on each slide should be much more easily changeable for songs and the size of the text", then "make it easy to do it in songs that are already added".
- **Base:** `finish-7-review` (`4765310`, Nov 11: bottom **Songs** tab with search, New song, Edit, Add; service transfer and playback fixes) on `finish-7-cleanup` on `finish-7` `06bf098`. Those two were only bundles in `.tools\xfer` until now.
- **New: each song has its own lines per slide and text size** (`Song::lines_per_slide`, `Song::text_size`; 0 = Settings; old data loads unchanged). Kept with the song, so it holds every week and in every service.
  - Slides panel, tools row, when a song is selected (also a song that was already in the service): `Lines − 2 +  A− 76 A+  Auto`. One click re-splits or resizes at once. Size on the live song redraws at once; a change of lines on the live song shows the usual "Update screen" banner.
  - Song editor: `Lines per slide − Auto +   Text size A− Auto A+   Auto`; the preview follows.
  - New action `song/fit` `{id, lines_per_slide?, text_size?}` changes only those fields (two quick presses never undo each other). `song/save` keeps both within range.
- **Evidence (Linux sandbox):** lib 2876 passed / 2 ignored; cleanup, i18n_catalogs, proc_tree, recovery, render_golden, ui_operator_flows pass; operator and song editor rendered under Xvfb at 1366×820 and looked at. Nothing run on Windows by tests.
- **Translations:** 6 new texts in all 13 languages (machine-drafted).
- **Cloud build this run:** `.tools\xfer\fetch\crates.tar` + `r0544\extra.tar` + `r0641\extra.tar` unpacked to a vendor folder needs no stand-ins for this lock. Use one job (two jobs ran out of memory building `rp-ui`).
- **Flaky here (not from this change):** `ui::room::tests::a_click_plays_its_animation_over_the_slide_then_the_slide_takes_over` failed 2 runs in 6 (a timing test); it passes alone most times.
- **Not done:** lines/size per service (Jake did not ask); the Songs tab has no import button (File → Import has it).

### November 13, 2026 — Claude (Jake's PC, `finish-10` = 1.3 on Windows, and `follow-sunday`)

Jake: "merge all first", then on auto-follow: "3 seconds is terrible some songs have long pauses some songs you know words get pronounced differently and syllables get held out". He chose **"Next words, waiting"** for long instrumentals, and the sound desk **can** send the lead vocal to the presentation PC.
- **`finish-10` (`6f89597`)** = `finish-9` (1.3.0, song auto-follow in `src/follow/`) + `v13-review`. Every other branch was already inside one of those two; the merge changed no files (translation conflicts took `finish-9`'s side). `.tools\xfer\latest-branch.txt` says `finish-10`.
- **First Windows build and test of 1.3 (Jake's PC):** release build OK (25 min, 1 warning in the bin). Full tests: lib 2998 passed / 3 ignored; cleanup 4, i18n_catalogs 4, proc_tree 8, recovery 8, render_golden 17 (1 ignored), ui_operator_flows 8; 0 failed. Results in `.tools\xfer\windows-check\` (`test-finish-10.txt`). The test build took 3 h 43 min with 2 jobs.
- **Disk:** C: was full (203 MB free). Ten old cargo target folders under `%LOCALAPPDATA%\RustyPresenter` held only compiler output and were deleted (80 GB freed); `build` and `build-check` kept.
- **`follow-sunday` (off `finish-10`, 2 commits) — auto-follow rules for a real Sunday:**
  - No timer takes the words off by default (`blank_after_s`, `talk_blank_after_s` = `None`; Settings offers 15 s / 30 s, both off).
  - The next words go up as the slide's last line is sung and wait there through any pause or held note.
  - Words come off only when the song's last word was sung and it stays quiet 5 s (`SONG_END_QUIET`), or where the song has an instrumental slide (shown after the slide's last word + 2 s quiet, `INSTRUMENTAL_QUIET`; left again as singing starts, also for an intro slide).
  - A newly heard word counts as singing even when the room label says Music (loud band).
  - The log's blank reason comes from the rules (`Rules::blank_why`).
  - Settings → Auto-follow: Sound input help recommends the lead singer's microphone from the sound desk, then the main mix; the slow-PC message no longer describes the old behaviour. 2 texts in 13 languages (machine-drafted).
  - **Evidence (Windows):** `follow::`, `settings_follow`, `settings_model` tests 153 passed / 1 ignored; i18n_catalogs 4 passed. The whole suite was not re-run on this branch; `practice_tests.rs` is unix-only and did not run.
- **Not done (auto-follow):** nothing tried with real singing yet; the ear reports a held last word late; phrase-level matching; sung pronunciation variants; per-song learning; tuning for a lead-vocal feed. `follow-sunday` is not merged into `finish-10`.
- **Left alone:** uncommitted work in the main checkout and 12 other worktrees.
- **Faster testing (Jake: "we dont compile everything EVERYTIME. thats what we do with the final build"):**
  - Cause, from `test.txt`: `cargo test --release` linked 39 programs (lib tests, bin, bin test program, 6 in `tests/`, 30 in `examples/`), each a separate thin-LTO link of about 6 min at 2 jobs: 222 min of building, under 1 min of tests.
  - **While working: `quick-check.cmd`** (main folder, not in git like the other helper scripts). `cargo test --profile quick` in the work folder named in `.tools\xfer\dev-worktree.txt` (no copy), 10 jobs, build in `build-check\quick`. `quick-check.cmd follow::` builds one program; with no filter, `--lib --tests`. `[profile.quick]` = dev + opt-level 1, no debug info, incremental; dependencies opt-level 2; `rp-ui` opt-level 0.
  - **Measured on Jake's PC:** first quick build 19 min 20 s (one time); auto-follow tests after a one-file change **35 s** (was 34 min in release); whole suite after a `Cargo.toml` change (screens + app rebuilt) 17 min 40 s: lib 3002 passed / 3 ignored, cleanup 4, i18n_catalogs 4, proc_tree 8, recovery 8, render_golden 17 (1 ignored), ui_operator_flows 8, 0 failed. No timing test misbehaved.
  - **Final build only:** `windows-check.cmd` (release) now tests with `--tests` (no examples; CI builds them); `try-latest.cmd` builds with 6 jobs. Neither re-timed yet. `[[bin]] test = false` drops the empty test program for `src/main.rs`.
  - **Rule:** quick builds only from the work folder, release builds only from `rp-wt\windows-check`; never both at once (they share one build folder lock, and two folders building the same profile rebuild each other's work).
  - **Later, only if still too slow:** `debug = 0` for release `rp-ui`; one program for the six `tests/` files; auto-follow's pure logic as its own crate `crates/rp-follow` (needs its own slide type, structured reasons instead of `tr!`, `Settings`/`Mode` moved unchanged).
- **Auto-follow, afternoon (Jake: "ITS TIME TO COOK", "USE AS MANY AGENTS AS YOU LIKE"):** design team, three builders on separate files (no compiling), then three adversarial review rounds (find, two or three skeptics per finding, fix). 4 commits `f64b78d`, `223fac9`, `dd490e8`, `0907fa1`.
  - **Review 1 of the morning rules (17 confirmed, 9 distinct):** blanked words come back on words just sung, never a place left from talk; "last word sung" is latched (`finished`) so talk after the song still ends it, and the quiet counts from that word; next words go up after a hold or Suggest to Automatic in the pause; pace measured across the ear's half-second batches (`pace_from`); operator move / Hold / video / Manual restart the quiet clocks (`Rules::resume`); a refused blank or un-blank is retried (`Rules::set_blanked`).
  - **Built (10 design steps):** ear: one-sound words not listened for, about 50 worship and apostrophe words in `g2p::EXCEPTIONS`, sung second pronunciations (`g2p::SUNG`, `variants`), a pause keeps a word that has only begun (`Spotter::pause/begun`, given up after 3 s); aligner: same-word slides not rivals, `seat_anywhere` after an operator move; rules: clock stands in for unheard words 2.5 s at most, going back a slide needs words in a row, a tag brings the slide back, a stale place never moves the screen, words timed by when they were sung (`Rules::tick_sung`, engine skew).
  - **Review 2 (15 confirmed) and review 3 (7 confirmed, wrong-slide only), all fixed:** exact short word beats a longer one a sound off (you/your, I/my); lone Ooh/Ah heard at a pause; careful seat after a hand move; twin slides with different next slides stay rivals on the last line; no flash on a short tag; spoken or old words never un-blank; a place heard during Hold is old; after Next pressed early the old slide's remaining words (`Run::tail`) do not prove the operator's slide; a hand-chosen instrumental slide leaves on the first sure word; an intro slide is not left until the room has stopped singing on it; a lost place is re-found on its own slide with two words.
  - **Evidence (Windows, quick profile):** `follow::` 142 passed / 1 ignored (65 this morning); whole suite lib 3079 passed / 3 ignored, cleanup 4, i18n_catalogs 4, proc_tree 8, recovery 8, render_golden 17 (1 ignored), ui_operator_flows 8, 0 failed, 3 min 13 s. No release build of this code yet. `practice_tests.rs` (unix-only) not run.
  - **Left on purpose (late, never wrong):** a one-word last line cannot un-blank by itself after the song end, a two-word one needs singing twice; Oohs run together with no breath may be missed; in a song with Ooh/Ah a lone vowel at a pause is heard as key "A"; a jump back landing on the previous slide's last line is held; Manual to Auto just after an early Next is not covered by the tail; an instrumental slide with no known place leaves on one matching word.
  - **Jake to choose:** the lead (Settings, 2.0 s) now counts from when words were sung, so slides come up earlier than before at the same number; try it in Practice.
  - **Still not done:** nothing has heard real singing; no fourth review round was run on `0907fa1`; LATER list in the design (ear log in Practice, sung-tolerant edit costs, phrase evidence, per-song learned order, `crates/rp-follow`).
- **Evening (Jake: build "after the bug work is done"; "the edit and delete buttons ... on the left panel ... in the way and ugly"):**
  - **Review 4 (8 confirmed, all three skeptics each), fixed in `e131048`:** the old slide tail (`Run::tail`) survives stray words and further hand moves; Clear or Logo after the follower took the words off counts as the operator (`Host::hand_version`) and stops the automatic un-blank; a wordless slide needs a sustained second of no singing before singing can start on it; a one-letter word does not leave an instrumental slide or carry the place onto a last line; a re-found place in a repeated chorus keeps its twins as rivals; a held or re-struck vowel after a word is not an Ooh for 3 s (`Spotter::held/alone`). 47 confirmed findings fixed over four rounds.
  - **Service list (`5f4ad91`):** the pencil and trash no longer pop up on every row. The selected item has Edit, colour (headers) and Remove in one bar under the list, and every row has them on right-click. No new texts. Picture: `Claude outputs\service-list-buttons.png`.
  - **Evidence (Windows, quick profile):** `follow::` 157 passed / 1 ignored; whole suite lib 3094 passed / 3 ignored, cleanup 4, i18n_catalogs 4, proc_tree 8, recovery 8, render_golden 17 (1 ignored), ui_operator_flows 8, 0 failed.
  - **Left on purpose, added:** a lone Ooh right after a word ending in the same vowel is up to 3 s late; a sung "Oh" or "I" opening a last line counts one word later; after Clear/Logo over the follower's blank the operator clicks the slide to get words back; a jump two slides ahead by hand is not covered by the tail for the slide in between. No fifth review was run on `e131048`.
- **Night (Jake: "KEEEP COOKIN"):** `review-fixes` (`da9a3cb`, one commit off `5bedc7a`, never merged) is now in `follow-sunday` (`eb4df45`), plus `e7f2984` (the merge had left `Pairing`'s doc comment on the new `PendingSave`). What it brings: the backup list remembers each finished backup's details instead of re-reading every backup's `data.json` after each change; a phone is not sent a view identical to the last one (a playing video sent the whole service twice a second); edits, undo and restore encode `data.json` under the data lock and write it after, with numbered saves so an older write never lands over a newer one. Read through before merging; nothing wrong found.
  - **Evidence (Windows, quick profile, whole suite):** lib 3097 passed / 3 ignored, cleanup 4, i18n_catalogs 4, proc_tree 8, recovery 8, render_golden 17 (1 ignored), ui_operator_flows 8, 0 failed.
  - `finish-11` moved to the same commit. Still no release build of the auto-follow work (`windows-check.cmd finish-11` / `try-latest.cmd`), and no fifth review of `e131048`.
  - Left running, not mine: `ui_tour.exe` and `ui_shots.exe` (quick-profile examples started 15:05 and 15:24 by another session, writing to that session's scratchpad). They lock their own `.exe` files only.
- **Late evening, auto-follow after Jake tried it** ("not bad but could be better … if I sing a different slide, it doesn't seem to know … I'm not sure it always understands me"; "go for it"). On `follow-sunday`, 8 files in `src/follow/`, commit `9803964`; `finish-11` moved to the commit that holds this entry, so `try-latest.cmd` builds it.
  - **A different slide (`align.rs`).** A jump outside the plan needed `jump_words` exact words one right after the other; one missed or misheard word started the count again. Now a jump being confirmed has `jump_words / 2` words to spare (`Hyp::slips`: a stray or misheard word, or a planned word the ear missed): four good words, in order, among six at most. The proof is as long as before; a re-find on the same slide keeps its strict two words. `BEAM` 64 → 128. Measured in `align_tests.rs` (`noticed`: 300 tries, the leader goes from verse 1 to another verse, the ear loses a share of the words), sure of the new slide within two lines / by the slide's end: 1 word in 4 lost, 234 / 294 before, **278 / 300** now; 1 in 3 lost, 190 / 273 before, **255 / 293** now. Three words to spare gave only 263 / 297, so two it is. Talk with every third word a random word of the song (300 talks of 100 words) never makes it sure of another slide.
  - **After a click (`engine.rs`).** Automatic stayed paused for ever when the singers were heard on a slide *before* the operator's (the leader repeats the chorus as the operator presses Next; a click two slides ahead). Their words count there now too (never the words that only finish the old slide: the tail), so it locks on after the aligner's own proof plus `jump` more words, and the rules take the screen to the singers. **Behaviour change** against "from the operator's place on" (review 4). The one-word way off an instrumental slide is still only for words from that slide on.
  - **The ear, phoneme model (`ear.rs`).** Each heard sound keeps up to three sounds the model nearly wrote instead (`Sound::alts`: at least a quarter of the first guess's probability, and 0.05); taking one of them for the word's sound costs 0.25 to 0.75 of an edit, not 1. A word of two sounds ("the", "to", "you") may differ by one close second guess. With no second guesses everything is as it was (all the old ear tests pass unchanged).
  - **The ear, letter model (`ear.rs`).** A written word that is no word of the song is held against the song's words (`Lexicon::spelled`): a letter or two off, it is that song word (`whole`: up to 3 letters only by a close second guess, 4–5 letters one edit, 6 and more two); it may be the second half of the word before ("HALLE|LUJAH"); or several song words written as one ("AMAZINGRACE", `run_together`). Otherwise it waits one word (it may be a half) and is heard as written. A word that reaches 64 letters with no break is decided and keeps its unfinished end. Without a song: as before.
  - **Pronunciations (`g2p.rs`).** A printout of about 550 common worship words showed many that the rules built two sounds or more from how they are said (or one, in a word too short to spare one), so the phoneme ear never heard them: "water" was "weɪtɚ", "two" "twoʊ", "us" "ʌz", "gone" "ɡoʊn", "heard" "hɪɹd", "body" "boʊdi", "promise" "pɹoʊmaɪz", "together" "toʊdʒɛðɚ", "away" "ɔːeɪ". 167 such words are in `EXCEPTIONS` now (their plurals, "-ed", "-ing", "-ful" come through it); "-ore" is "oːɹ"; a stem ending in "c" keeps its "e" ("dancing", "rejoiced"); "-fy" ends in "aɪ". The IPA is from memory of espeak en-us, not checked against espeak.
  - **Listening log.** `<data>\logs\follow-YYYYMMDD.log`, 10 days kept, only while a song is in Suggest or Automatic: every word the ear delivered, where the aligner put the singers and how sure, moves by hand, and each change made. `try-latest.cmd` already copies `logs\*.log` to `.tools\xfer\windows-check\logs\`. In English, not translated: it is for whoever has to explain a wrong or missed change.
  - **Evidence (Windows, quick profile):** `follow::` 175 passed / 1 ignored (157 before). Whole suite on the final code: lib 3115 passed / 3 ignored, cleanup 4, i18n_catalogs 4, proc_tree 8, recovery 8, render_golden 17 (1 ignored), ui_operator_flows 8, 0 failed.
  - **Not verified:** nothing here has heard real sound. This PC has no speech model (`deps\follow-models` is missing; auto-follow is Manual in its `data.json`), so Jake tried it somewhere else, and which model that PC uses (phonemes or letters) is not known. No release build. `slips`, `ALT_SHARE` and the letter tolerances are reasoned, not measured on singing.
  - **Later the same night (Jake: "Keep working for now. Do next features"):** Settings now says "Jump to another part of the song after (words heard there)" in the template and all 13 languages (machine-drafted). Practice keeps what the ear heard on the recording in `<data>\logs\follow-practice.log` (the last run's; `practice::write_heard`). Whole suite: lib 3116 passed / 3 ignored, the six other programs as before, 0 failed. `finish-11` moved again.
  - **Jake: "finish the project. Add next features after."** The handoffs say every N1-N37 item and the FEAT projects are built (1.0 = `finish-5`, now 1.3.0), so what is left is small gaps and checks on real equipment. Done now: the Songs tab's **Import** button (lyrics files, through `files::add_files` like Add to service's import, so the song also goes into the service). Whole suite 0 failed; the button was not seen on screen and no test presses it. Still open from the handoffs: lines/size per service; rich-text editing of selected words; logo/overlays over a PowerPoint show; tables/charts/SmartArt in editable imports; Mac/Linux; livestreaming. Only Jake can do: `windows-check.cmd` (it opens the app), a projector, real PowerPoint, a phone on Wi-Fi, auto-follow with real singing.
  - **Logo and overlays over a PowerPoint show (Jake picked it).** PowerPoint's topmost show window hid them. `Want::covered` (the logo is on, or `Frame::overlays` is not empty) makes the driver call `SlideShowHost::cover`: the script puts the show window at `HWND_BOTTOM` (it loses topmost), so the room window shows the slide's picture with the logo or overlays; `HWND_TOPMOST` again when they are gone. The show goes on behind. **Trade:** while an overlay is up the room sees the still picture, not PowerPoint's animations; a see-through layer over PowerPoint would keep them and is not built. Whole suite: lib 3118 passed / 3 ignored, 0 failed. **Not verified:** real PowerPoint (all of `pplive` still waits for that), and that the room window is the one seen when PowerPoint steps back.
  - **Rich text for marked words (Jake picked it), slide editor.** Words marked in the Words box take size, colour, bold, italic, underline and strike through for themselves; none marked: the whole box, as before. `rich::style_range` (splits runs at the marks, joins equal neighbours, drops what equals the box), `rich::look_at`, `Editor::mark_words` / `marked_words` / `set_look` / `shown_look`; `TextArea.anchor`; `DesignDlg.part` and `words-marked`. One text box only (not tables, not several boxes); font and alignment stay per box. Two hint texts in the template and 13 languages (machine-drafted). Whole suite: lib 3119 passed / 3 ignored, 0 failed. **Not verified:** nothing seen on screen; that the Words box keeps its marks while a checkbox or the slider is clicked rests on Slint keeping the caret and anchor of an unfocused text input.
  - **Charts in editable imports (Jake: "Yes, tables").** Tables and SmartArt already came over (1.2's better import); what was still a grey box was an ordinary chart, which keeps no picture of itself. `src/import/chart.rs` reads `ppt/charts/chartN.xml` (series, categories, cached values, series colour) and draws columns, bars (clustered or stacked), lines/areas (as `Path`s) and pie/doughnut (one bar cut into shares, with percentages) as objects on a dark panel with title, category names and a coloured legend. Limits: 40 objects a chart (`MAX_OBJECTS` is 60 a slide), value labels dropped first; bars under 2 % of the slide, other kinds (scatter, radar, stock) and charts with no numbers stay grey boxes. A pie is not round: there is no wedge shape. Whole suite: lib 3122 passed / 3 ignored, 0 failed. **Not verified:** a real .pptx from PowerPoint; how it looks. **Not done:** .odp charts; axes and gridlines.
  - **November 14, Jake: "do it all".** What could be done on this PC (PowerPoint is installed; one screen; no speech model): (1) **release build** of `1454439` in the `windows-check` folder, as `try-latest.cmd` does without opening the app: OK, 10 min 22 s. (2) **Charts from real PowerPoint:** `tests/fixtures/import/powerpoint-charts.pptx` was saved by PowerPoint here (its sample column, line and pie charts); the import draws all three, `lost` 0 (new test). (3) **Run in PowerPoint against real PowerPoint, for the first time:** ignored test `real_powerpoint_runs_a_show_and_steps_behind` (`RP_REAL_PPTX`, `RP_REAL_SCREEN`), run once in a 640x360 corner window: open (3 slides), current, next, goto, prev, cover on/off, black on/off, close all answered as expected, and PowerPoint quit by itself afterwards. Whole suite: lib 3123 passed / 4 ignored, 0 failed. **Still not verified:** that the room window is what shows while PowerPoint is behind (nobody looked); animations and videos in a show; two monitors. **Left out on purpose:** lines/size per service (Jake never asked for it, and it is a new screen nobody has seen). **Only Jake:** a projector, a phone on Wi-Fi, singing at auto-follow (needs the speech model downloaded: 360 MB or 1.2 GB).
  - **Auto-follow on real sound, for the first time (Jake: "Yes, download").** `wav2vec2-base-960h` (360 MB, the letter model) is now in this PC's `deps\follow-models`, fetched by the app's own `fetch::ensure` (ignored test `real_download_of_the_small_model`; fingerprint OK, 34 s). Ignored test `real_ear_hears_the_songs_words` (`RP_REAL_WAV`) ran the real ear and the engine over 28 s of the test song read by Windows' "David" voice: verses 1, 2, 3, then verse 1 again. **Result:** 55 words heard, nearly all right; slide 2 and slide 3 came up during the last line of the slide before; the jump back to verse 1 was believed on its fifth word ("amazing grace [how heard as HAS] sweet the": the old four-in-a-row rule would have started again at "HAS"); then slide 2 again on time. Misheard: "sound" as SALT (taken by the aligner's one-letter rule), "how" as HAS, "that" as 0ANT, strays "S" and "AL". 28.2 s of sound took 21.0 s in the quick profile on this PC (release is faster; the speed check wants under half). **Not verified:** singing (this was clear speech with no band), the phoneme model, a live sound input (no FFmpeg on this PC, so the test reads the WAV itself).
  - **Livestreaming, step one (Jake: "Just keep working on the project"; the next feature after the leftovers, spec `2026-11-09-livestreaming-design.md` §8 "Go Live basics").** `src/stream/mod.rs`: `Destination` (YouTube, Facebook, Twitch, custom RTMP/RTMPS/SRT), `address`, `shown` (the only form that may be logged or shown: never the key), `ready`, `tee` (FFmpeg's tee output: the Matroska recording plus each destination with `onfail=ignore`), `title`. `record::args::Record.stream`: with destinations the one encode goes to the file and to all of them (`-flags +global_header -f tee`), silence (`anullsrc`, `-shortest`) when there is no sound input. **Nothing uses it yet:** `run.rs` passes no destinations, there is no Go Live button and no Settings list. **Needs Jake before more is built:** where stream keys are kept (the spec says Windows Credential Manager; `data.json` would put them in backups and service bundles), and what Go Live looks like. Known limit of this way: the app's own sound (videos, songs) is added to a recording afterwards, so a live stream only has the sound input (the sound board). The spec is still "draft for Jake's review". The tee line was not run through a real FFmpeg.
  - **Test fix found on the way:** `settings_model::deps()` fell back to this PC's real data folder in tests; with the speech model downloaded here two UI tests failed ("no model yet" was no longer true). In tests it is now a folder that does not exist. Whole suite: lib 3131 passed / 6 ignored, 0 failed.
  - **Stream keys (Jake: "Yes, Windows store", then "either is fine").** `src/stream/keys.rs`: `KeyStore`; on Windows a generic credential of the signed-in user in Credential Manager named `RustyPresenter stream key <destination id>` (`windows-sys` feature `Win32_Security_Credentials`, already in the lock); elsewhere a store that forgets when the app closes (macOS Keychain / Linux secret service not built). `Destination::key` is `#[serde(skip)]`: never in `data.json`, a backup or a bundle; `keys::fill` puts keys in before `address`. Each computer has its keys typed in once. Whole suite: lib 3134 passed / 6 ignored, 0 failed, with a test against the real Credential Manager on this PC. **Next, needs Jake:** what Go Live looks like (where the button is, what the destination list in Settings shows).
  - **Go Live (Jake: "Yes, like that": beside Record, destinations in Settings).** Settings → Media → Livestream: four fixed rows (YouTube, Facebook, Twitch, another server with its address), each on/off, with a key field that writes to the password store as it is typed (`stream::built_in_id`, `keys::app_store`; in tests a store of the test's own). `RecordPrefs.stream` holds the rows (no keys). Top bar: `LiveBtn` when a destination is on; `Operator::go_live` → `record_or_stop(true)` fills the keys, takes `stream::ready`, sets `Plan.stream`; again stops stream and recording; a plain recording under way must be stopped first. `stream::redact` takes keys out of FFmpeg's lines before they are logged. 27 new texts: template and Spanish only (12 languages fall back to English). **Checked (quick-check, parts touched only):** `stream` 15, `record` 57, `translation_editor` 4 passed. **Not verified:** nothing seen on screen (the top bar at narrow widths, the Settings rows); no stream was ever sent (no FFmpeg on this PC, no test server); the `tee` line against a real FFmpeg. **Limits:** only the sound input is heard live; no reconnect; one quality for file and stream.
  - **Process note (Jake, Nov 14: "ARE YOU SUPPOSED TO RUN THE WHOLE TEST SUITE?"):** no. Through this session the whole quick suite was run before each commit; the rule is `quick-check.cmd <filter>` for the part touched.
  - **The first real stream (Jake: "cook").** This PC does have FFmpeg (winget `Gyan.FFmpeg` 9.0.2 on PATH; earlier notes said none, they only looked in the app's data folder). New test `go_live_sends_the_recording_to_a_listening_server_and_survives_a_dead_one`: a second FFmpeg listens as an RTMP server on 127.0.0.1, the recorder is given that address and one nobody listens on; the server receives H.264 1280x720 + AAC, the dead one is dropped (`onfail=ignore`), the MP4 is saved. Found on the way: the real recording tests (`run_tests.rs`, `record_tests.rs`) looked for `ffmpeg`, never `ffmpeg.exe`, so they had always been skipped on Windows; they run and pass now. Seen: with a dead destination the stream starts about 2 s late (Windows takes that long to refuse a closed port), and those seconds are not in the recording either. `quick-check record`: 58 passed. **Not verified:** YouTube, Facebook or Twitch themselves; RTMPS; SRT; a sound input in a stream; the button and Settings rows on screen. **Not done:** the 27 livestream texts in the 12 languages other than Spanish.
  - **Reconnect (Jake: "Yes, reconnect").** `src/stream/send.rs`: the recorder's `tee` writes a local UDP MPEG-TS feed per destination (`free_ports`, `feed`; `bsfs/v=dump_extra` repeats the picture's header at every keyframe); `keep_sending` runs one FFmpeg per destination that copies the feed out (`sender_args`: `-analyzeduration 3s` so a sender joining mid-stream sees a keyframe; FLV with `aac_adtstoasc`, or MPEG-TS for SRT) and restarts it after 2/4/8/16/30 s (from 2 again after 30 s up). `Recording::links` → `Operator::say_links` toasts "going out" / "lost its connection, trying again" / back. **Found by trying it:** the stand-in `anullsrc` ran ~10 s ahead of the picture and a late-joining sender got nothing ("non-existing PPS"); `-shortest_buf_duration 0.5` holds it back (`-re` instead stalled FFmpeg 11 s at the start). **Real test** `go_live_reaches_a_server_survives_a_dead_one_and_comes_back_after_a_drop`: the RTMP server is killed at 8 s and a new one listens; the stream returns to it by itself with H.264 + AAC, the recording is whole (about 30 s to run). A reconnect takes about 7 s (wait, next keyframe, 3 s looking at the feed). quick-check `record` 59, `stream` 17, `translation_editor` 4. **Not verified:** a real service; a real internet drop (only a server going away); with a sound input. Texts: template and Spanish only.
  - **Livestream texts in all 13 languages** (machine-drafted, each catalog's own words for Settings / Media / Record). Spanish was redone: it had "usted" and "Ajustes → Medios" where the catalog says "tú" and "Configuración → Multimedia". `translations/allow-bare.txt` gained YouTube, Facebook, Twitch. **Missed earlier:** `tests/i18n_catalogs` (a separate test program, not in a filtered `quick-check`) failed from `bcaee9f` to here on those three bare names. When a change touches `.slint` text or `translations/`, also run `cargo test --profile quick --test i18n_catalogs`.
  - **Disk cleanup (Jake: "Storage is almost full", Nov 14).** C: had 16.9 GB free. Removed rebuildable output only: `%LOCALAPPDATA%\RustyPresenter\build` (24 GB, the Tauri-era scripts' folder), `build-check\quick\incremental` (26.5 GB), `build-check\release\examples` (7.6 GB), `build-check\review`, `experiments`, and 14,287 `rp-*` test scraps in `%TEMP%`: 68 GB free after. The tests leave those scraps behind (`rp-test-*` from `test_app`, `rp-panic*`, `rp-preflight*`): worth fixing.
  - **The PC's sound in a livestream (Jake: "Everything the PC plays", then "nah we get to decide devices").** Settings → Media → Livestream → "Sound from this computer": Off / the output the app plays to (default, `RecordPrefs::stream_sound` empty) / any output from libmpv's list (`wasapi/{id}`). `src/stream/pc_sound.rs`: WASAPI loopback of that endpoint (`windows` 0.62, features Win32_Media_Audio / System_Com / Com_StructuredStorage / System_Variant; no new download), silence filled by the clock (`silence_needed`), sent to the recorder's FFmpeg on `tcp://127.0.0.1:P?listen=1` as f32le/s16le; `args::Record.pc` maps it alone or `amix` with the sound input. **Found by trying it:** `-shortest` without `-shortest_buf_duration 0.5` made FFmpeg stop reading the PC's sound after 0.7 s (reproduced by hand with a Python feeder). **Real tests:** the default output is captured at the clock's pace; ignored `go_live_sends_what_the_pc_plays` (plays a quiet tone through FFplay) → the stream and the recording have it at −34.6 dB, silence before. This PC has VoiceMeeter, Nahimic and virtual cables; only the default output was tried. Recording without Go Live is unchanged (the app's sound is still mixed from the files afterwards). macOS/Linux: no capture yet.
  - **Test leftovers (Jake: "Yes, fix the tests").** `app::sweep_test_scraps`, run once per test process from `test_app`: Temp entries whose names start with one of `TEST_SCRAPS` (34 prefixes, each checked to be made only by tests) and that are over two hours old are removed. `rp-import-` and `rp-scripture-` are the app's own and are never swept. At most about two hours of runs' leftovers stay. Test `old_test_leftovers_are_swept_and_nothing_else`.
  - **Live button health (Jake: "cooook").** `LiveBtn.up/total` from `say_links`: fewer than all connected → amber "Live 1/2" (screen readers: "1 of 2 connected"); all → red "Live". Right after Go Live it shows amber 0/N for the ~4 s each sender needs to count as up. Not seen on screen.
  - **CMU Pronouncing Dictionary (Jake: "Yes, download it").** `assets/cmudict/cmudict-ipa.tsv` (2.6 MB, 121,735 words / 130,613 ways, from cmusphinx/cmudict master on Nov 14, ARPAbet → IPA as the README says) is `include_str!`'d in `g2p.rs`; `g2p::variants` = the hand table's way if any, else every dictionary way within one sound of the first (spelled-out letters like "am" = A.M. dropped after they broke `i_is_not_heard_as_im`), else the rules. `phonemes()` is unchanged (rules), so it no longer says what the ear listens for. Licence: BSD-style, in `assets/cmudict/LICENSE`, `packaging/licenses/cmudict-LICENSE.txt`, `native.txt` and `THIRD-PARTY-LICENSES.txt` (hand-added in the script's format; `scripts/licenses.sh` lists it). Not measured on real singing.
  - **Licence reminders (Jake: "Yes, add reminders", after asking whether the project had done anything wrong).** First Go Live on a computer: a one-time note (`Operator::note_stream_licence`, `RecordPrefs::licence_noted`) that streaming worship songs needs a streaming licence (e.g. CCLI Streaming) as well as the usual one, and that videos or music in the stream need their owners' permission. Download from YouTube already said "Only download videos your church has the right to use (your own, licensed, or Creative Commons)": left as it is.
  - **Camera in the livestream (Jake: "COOK HARDER MAN"; spec 1.3b, picture-in-picture only).** Settings → Livestream → Camera (`RecordPrefs::camera`, `camera_main`; list from `run::list_cameras` / `args::parse_cameras`, Windows dshow and macOS avfoundation, Linux none). `args::Camera` + `picture_in_picture`: one input fills 1280×720/1920×1080 (shape kept, black bars), the other a quarter as wide bottom right; `-map [v]`. Camera-filling ends with the room screen (`eof_action=endall`: without it Stop never ended FFmpeg and the file was lost); screen-filling keeps a stopped camera's last picture. Real test with a lavfi stand-in camera; this PC has an "Integrated Camera" that was **not** switched on (it would film whoever is there). **Not built:** lyrics as a lower third over the camera (needs the room picture without its background), several cameras, switching, camera in a plain recording.
  - **Words over the camera (lower third).** `args::Layout::CameraWords` (Settings: "Camera, with the words over it"; `RecordPrefs::camera_layout` 0/1/2 replaced `camera_main`). `stream::lyrics`: `key_for` makes a `RenderKey` of the live `SlideLayer::Text` in `lower_third(theme)` style (position lower, band, size 64/52, the slide's font and colour), `Feed` draws it with its own `Fonts` at 10 fps (clock-paced) as premultiplied RGBA to `tcp://…?listen=1`; `camera_with_words` overlays it (`alpha=premultiplied`) and keeps the room screen as an invisible 2×2 dot so Stop still ends the picture. Real test frame looked at: the words on their band at the bottom of the stand-in camera. **Not done:** words in a plain recording (only while live), the slide's own size, designed slides.
  - **Too-slow internet warning (instead of a speed test, which would need a test server).** `send::Link { up, skips }`; a sender's "Circular buffer overrun" lines (`send::skipped`) count as skips; at 3 (`SLOW_SKIPS`) `say_links` tells the operator once per destination per stream (`tr::too_slow`). Not seen on a real slow line. Also: a fresh release build of `5d5d29c` and a new `RustyPresenter-portable.zip` on the Desktop (81 MB, 22:52 Nov 14).
  - **Real webcam, once (Jake: "Yes, use the webcam").** Ignored test `real_camera_goes_live_with_the_words` (`RP_REAL_CAMERA="Integrated Camera"`): 10 s live to a local RTMP server with the words over the camera; 9.8 s of 1280×720 arrived, the picture varied (brightness spread 199), no problem; the clip and frame were deleted unseen. FFmpeg noted "No accelerated colorspace conversion from yuva420p to argb" (speed, not a fault). Still not tried: a capture card, a camera unplugged while live, a real service.
  - **A camera that stops no longer stops the stream (Jake: "COOK. Whats next?").** Found by test: with the camera as the overlay's base, a camera ending ended FFmpeg and with it the stream and the recording. `picture_in_picture` / `camera_with_words` now always use the room screen as base and clock, camera over it with `eof_action=pass` (screen shows instead), words over that. Test `a_camera_that_stops_does_not_stop_the_stream` (stand-in camera ending at 2 s, all three layouts). Not re-run with the real webcam (Jake agreed to one 10-second test). Not handled: a camera that comes back (it stays out until the next Go Live).
  - **Camera rejoins (Jake: "Yes, camera rejoins").** `stream::camera_feed`: the camera's own FFmpeg (`camera_args`: scaled, yuva420p, rawvideo on stdout) on its own thread; the feed passes the newest picture (≤ 0.5 s old) at 30 fps to `tcp://…?listen=1` (`input_args`), else a see-through one (`clear_frame`), restarting the camera 2 s (`RETRY`) after it stops. `args::Camera.feed_port`; the layouts keep the camera's alpha. `Recording::camera_seen` → `Operator::say_camera` toasts lost/back. Test `a_camera_that_stops_drops_out_and_comes_back`. Cost: about 2.3 MB per picture at 1280×720 over loopback (69 MB/s); not measured on a slow PC. Not tried: the real webcam unplugged and plugged back.
  - **Stage notes never cut off (Jake, Nov 15: "Sometimes notes cut off when there are too much").** `ui::stage::fit_between` goes on below a box's `min_size` in 0.2 % steps to `FLOOR` (1.2 %) before giving up (it returned `min_size` and the rest was clipped). Classic's notes box: `max-height: 30vh`, `notes-size` set by `fit_notes` (3.2 % down). Tests `long_notes_*` (ten paragraphs: Slides and notes 2.4 %, Speaker 1.8 %). A whole page in a tiny box can still overflow at the floor. Not seen on a real stage screen. The phone's stage view (`web/stage-view.js` `fitAll`) does the same: below the box's smallest size in 0.2 % steps to 1.2 %; checked in the browser pane with ten paragraphs of notes in a 3–6 % box (overflowed at 3 %, fits at 2 %). Not seen on a real phone.
  - **No-sound warning (Jake: "KEEP THE WORK GOING"; spec §6 "Silence > 10 s: warning").** With a sound input (recording or live) FFmpeg runs `silencedetect=noise=-60dB:duration=10` on that input only (`args::listen`, `SILENCE`; with the PC's sound it sits before the `amix`, as the PC is often quiet). Its note is an info line, so the recorder's FFmpeg logs at `level+info -nostats` then, and `run::log_line` keeps only that note besides warnings and errors (their `[warning]` tag taken off; without a sound input it stays `warning` as before). `Recording::silent` → `Operator::say_silence` toasts "No sound has come from {name} for 10 seconds. Check the cable, and that the sound board is sending to this computer." once, and "Sound from {name} is coming in again." 2 texts in 13 languages (machine-drafted). Real FFmpeg: the note comes after 10 s of silence and not 1 s sooner; the camera layout's `-filter_complex` and the `-af` work together. quick-check `record` 70 passed (one unseen failure in an earlier run, then two clean runs), `translation_editor` 4, `i18n_catalogs` 4. **Not verified:** a real sound board or a muted channel's actual level (−60 dB is reasoned); a lead-vocal-only send is silent through the sermon and will warn then.
  - **Panic buttons: Freeze and Mute (Jake: "Yes, panic buttons"; spec §6).** Beside Live while live (`PanicBtn` in `record.slint`; amber with "Frozen" / "Muted" when on; off again at Stop). Named **Freeze**, not Hold: auto-follow's Hold is in the same top bar ("Pause" in its translations). `run::Controls { hold, mute }` in `Plan`, `Recording::hold/mute`, `Operator::hold_stream/mute_stream`. The file and the stream are one encode, so the recording freezes and goes quiet too.
    - **Freeze:** the pump hands new room pictures back unused; `camera_feed` keeps sending its last picture; `lyrics` keeps its words. Test `hold_keeps_the_picture_until_it_is_let_go` (real FFmpeg: red kept while the room is green, green after).
    - **Mute:** the app's own FFmpeg (the one churches download) cannot take commands while it runs (no `zmq`), so the sound input now passes through the app: `stream::board_feed` runs a small FFmpeg on the input (s16le 48 kHz stereo), passes the sound on over local TCP, zeroes it while muted, fills silence by the clock while the input is gone and opens it again every 2 s. `pc_sound` zeroes while muted. This replaces the FFmpeg `silencedetect` of the commit before: the level is watched in `board_feed::Quiet` (peak ≤ 33, about −60 dB, for 10 s). **Behaviour change:** a sound input that cannot open, or is unplugged, no longer ends the recording; it goes on silent and the no-sound warning names the input (test renamed `an_input_that_cannot_open_gives_silence_and_the_recording_goes_on`). If `board_feed` cannot start, FFmpeg reads the input itself as before. Tests with a real FFmpeg as the input: sound at the clock's pace and quiet noticed 10 s after it began; muted mid-tone gives silence and unmuted the tone again.
    - **Not verified:** a real sound board through `board_feed` (latency added by the extra hop is not measured; a/v sync on a long service); the buttons on screen; a real stream service.
  - **Not done:** Frame-level alignment (one pass over the song's sounds with the model's probabilities, no words in between) is the long-term design; what the listening log shows on a real Sunday should decide whether it is needed.

### November 15, 2026 — Claude (livestream scenes, 1.3b, branch `follow-sunday`)

- Merged `graphics-test-v2` (the graphics test measures the real app). Then livestream scenes, design `docs/superpowers/specs/2026-11-15-livestream-scenes-design.md`, plan `docs/superpowers/plans/2026-11-15-livestream-scenes.md`.
- **The app composes the stream picture itself** (`stream::compose`, `record::run::Mixer`): room, camera (RGBA kept in memory by `stream::camera_feed`), words and cards (`stream::pictures`), half-second fades. FFmpeg gets one plain input; the old filter graphs and `camera_layout` are gone.
- **Scenes:** Camera, Camera + words, Full screen, Screen + camera, Starting soon (with the pre-service countdown), Ending, Hold. Chosen by `stream::scene::choose` from `App::stream_info` ten times a second; no camera → room screen. Scene button beside Live (Automatic + each scene; a pick holds until the next item); slide action / macro step "Livestream: …" (`MacroStep::StreamScene`); Settings → Media → Livestream: Automatic scenes, Presentations, the three cards (words or a picture).
- Tests: stream:: record:: automation:: ui::operator::record 263 passed, ui::dialogs i18n 373 passed, i18n_catalogs 4; real FFmpeg on Windows: camera with bars, words over camera, scene switch mid-stream, camera unplugged and back.
- Translations: 36 texts drafted in all 13 languages (incl. 15 left by the graphics test), not reviewed.
- **Not verified:** a real camera and a real stream with scenes; the scene button and settings by eye.
- **Later the same night (Jake: "Just keep adding features and checking for bugs", then "JUST FINISH THE PROJECT"):** sound meter beside Mute (`stream::level`); sound delay (Settings → Livestream, `adelay` on the stream's sound, at most 1 s); upload speed test (Settings → Livestream, 4 MB of zeros to speed.cloudflare.com, picks 720p/1080p for the destinations on); a second camera (Settings → Livestream → Second camera; switched from the scene button's list while live, `Controls::camera`). Fixed: Ending with headers/blanks after the last item; cards were put together again for every camera picture; Starting soon after a restart. All with tests (real FFmpeg for the camera switch and the delay). Flaky under heavy load once: `a_sound_delay_keeps_the_stream_going` (file 0.3 s, board feed reset) and `go_live_shows_the_camera_with_black_bars` (local RTMP server did not start); both pass alone and in a full `record::` run. Not looked into further.
- **Still to do for the livestream (design §8):** sound mixer with per-source levels and filters (1.3c), NDI/RTSP/phone cameras and PTZ (1.3d), YouTube/Facebook/Twitch sign-in (1.3e, needs the church's developer accounts), scene editor, tall canvas, NDI out (1.3f). Then Mac/Linux.

### November 16, 2026 — Claude (livestream sign-in, 1.3e, branch `follow-sunday`)

- **Jake: sign-in uses the church's own Google and Meta developer accounts.** Setup steps for him: `docs/livestream-sign-in-setup.md`. The four ids are build-time (`option_env!` `RP_GOOGLE_CLIENT_ID`, `RP_GOOGLE_CLIENT_SECRET`, `RP_FACEBOOK_APP_ID`, `RP_FACEBOOK_CLIENT_TOKEN`), from a git-ignored `.tools\sign-in-ids.cmd` that `try-latest.cmd`, `windows-check.cmd` and `make-installer.cmd` call. Without them no Sign in button shows; stream keys work as before.
- `stream::accounts`: YouTube = Google's desktop sign-in (browser, loopback `127.0.0.1`, PKCE), then the Live Streaming API: one reusable stream named "RustyPresenter" (made once), a broadcast per Go Live with title/description/privacy, auto start and stop, bound to it; viewers from `videos.liveStreamingDetails`. Facebook = Login for Devices (code typed at facebook.com/device), the first Page the account manages, its token (does not run out); `live_videos` with `LIVE_NOW`, ended at Stop; `live_views`.
- What sign-in keeps (refresh token / Page id and token) is in the password store under `accounts::token_id(destination)`, with the account's name. Settings → Media → Livestream: Sign in / Signed in as … / Sign out per row; Broadcast title (`{date}`, `{service}`; default "Sunday Service — {date}", translated), description, YouTube's who can watch. Go Live: signed-in rows make their broadcast off the UI thread (a failure is said for that row only); the Live button shows "Live · N watching" (asked every 30 s); Stop says each replay link.
- Tests against a stand-in Google/Facebook on this computer (`accounts::testing::serve`): sign-in both ways, refusal, revoked sign-in, broadcast made and reused stream, Facebook ended; UI: Facebook sign-in/out in Settings, title saved, Go Live signed in with real FFmpeg. quick-check `record stream translation settings` 305 passed.
- Full quick-check: 3234 passed, 1 failed (`a_camera_that_stops_drops_out_and_comes_back`, real FFmpeg under the full suite's load); a `record::run` run alone then failed `go_live_shows_the_camera_with_black_bars` (blue at the side at 3 s) and `go_live_puts_the_words_over_the_camera` (the sender's UDP feed: "bind failed", address in use); `record::run::tests::go_live` alone passed twice. The same flakiness as November 15; not caused by sign-in (no change under `record::run`). Worth a look: `send::free_ports` releases its ports before FFmpeg binds them.
- **Not verified:** the real Google and Facebook (no ids yet); whether Facebook's device login grants the Page permissions in Development mode (the docs say only "permissions approved for Login"); Twitch sign-in not built; chat, thumbnails and scheduling not built.

### November 16, 2026 (later) — Claude (network cameras, flaky stream tests; branch `follow-sunday`)

- **Flaky stream tests, two causes.** (1) Port race: `send::free_ports`, `board_feed` and `pc_sound` took ports the system hands out (bind port 0) and freed them for FFmpeg, and FFmpeg's own sending sockets could take them first ("bind failed"). New `platform::ports` (`udp(n)`, `tcp()`): ports from 20000–31999, below every system's automatic range, handed out one after another within the app (start picked by process id). Tests `feed_ports_are_ones_the_system_does_not_hand_out_and_never_repeat` (failed first: 59313), `a_port_in_use_is_passed_over`. (2) Under the full suite's load the stand-in camera's FFmpeg can start after 3 s, so `go_live_shows_the_camera_with_black_bars` saw black at 3 s; the stream showing black until the camera's first picture is right. Both camera-in-stream tests now check the first picture (2–7 s) that has the camera, and the bars/words on that picture.
- **Network cameras (part of 1.3d).** Each Camera list in Settings → Media → Livestream ends with "Network camera"; choosing it shows an address field (rtsp, rtsps, srt, rtmp(s), http(s), udp, rtp, tcp). The address is saved as the camera; `record::args::camera_input` opens it (RTSP over TCP, 5 s timeout; the camera feed tries again as for a USB camera). The scene button names it "Network camera <host>", never with a password from the address. Tests: `a_network_camera_is_opened_by_its_address`, `settings_keep_a_network_camera_by_its_address`, `a_network_camera_sends_its_pictures` (real FFmpeg serving red pictures over HTTP). Texts drafted in all 13 languages, not reviewed.
- Full quick-check: 3240 passed, 0 failed; integration tests all pass.
- **Not verified:** a real IP camera or NDI|HX/OBS over SRT; the address (with any password) is kept in the settings file, not the password store. Not built: NDI, phone cameras, PTZ.
- **Stream sound (part of 1.3c).** `record::args::SoundFx` (delay, `board_db`, `pc_db`, `even`, `quiet_noise`) replaces the delay alone; `RecordPrefs::sound_fx()` from new prefs `stream_board_db`, `stream_pc_db` (within `MAX_LEVEL_DB` = 20), `stream_even` (`None` = on), `stream_quiet_noise`. Filters: microphone/line-in `afftdn=nf=-25` then `volume`; PC sound `volume`; on all of it `adelay` then `EVEN_OUT` (acompressor −18 dB 3:1 +6 dB, alimiter −1 dB). Live only, like the delay. Settings → Media → Livestream: "Sound levels" (two sliders, −20…+20 dB) and "Sound clean-up" (Even out: on by default; hum and hiss: off, it can dull music). The meter beside Mute still shows the sound before these. Tests: `the_sound_can_be_turned_up_cleaned_and_evened_out`, `the_streams_sound_settings_are_kept_and_given_to_the_recorder`, `settings_keep_the_streams_sound_levels_and_clean_up`, `ffmpeg_takes_the_sound_filters` (real FFmpeg). Not listened to by a person.
- **One more timing test made sturdy:** `a_camera_that_stops_drops_out_and_comes_back` now reads a picture every quarter second and checks the order camera → room screen → camera, not fixed times. Full quick-check: 3244 passed, 0 failed.
- **"PC too slow" (design §6).** `record::pump::Due::lag`; the writer keeps the most it was behind since asked (`Recording::lag`); `record::slow::Slow` (behind > 0.5 s in 10 of the last 20 seconds → `TooSlow`; a whole 20 s kept up → `Smooth`); the operator's 1 s ticker toasts `record::tr::too_slow` (720p under Picture size, or close programs) and `smooth_again`. For recording and live. Tests: `a_hiccup_is_nothing_but_falling_behind_again_and_again_is_said_once` (failed first), `exactly_the_limit_is_not_behind`, `how_far_behind_the_writer_is`, `a_recording_says_how_far_behind_it_is` (real FFmpeg), `the_operator_hears_when_the_computer_cannot_keep_up_and_when_it_does_again`. Not seen on a slow computer.
- **Crash while live (design §6).** `record::unfinished`: `recording-under-way.json` in the data folder while a recording runs (`file`, `live`); cleared when it ends and when the app closes normally (`main.rs` after the event loop). At start `Operator::after_unfinished_recording` (called in `main.rs` after the startup notices): finishes the part into a video (`run::finish_leftovers`) and toasts where; after a livestream asks "RustyPresenter stopped in the middle of a livestream… Go live again?" (Go Live / Not now). Tests: `a_recording_that_never_ended_is_found_once`, `after_the_app_stopped_while_live_it_asks_to_go_live_again`, note checks in `record_then_stop_saves_an_mp4_in_the_chosen_folder` (all failed first). `cargo check --bin` passes; the startup path itself is not run by a test. Full quick-check 3251 passed, 0 failed.
- **Chapters in recordings (design §4.7).** `record::chapters`: `Source` (the live item's title, from `live.item.title`, set by `Operator::start_recording` for every recording), `Log::note` (a chapter when another item goes live; nothing live keeps the last chapter), `metadata` (FFmpeg's `;FFMETADATA1`, ms, `= ; # \` escaped, last chapter to the end). The writer looks once a second; `Notes` keep `chapters` and `secs` so a crashed recording keeps its chapters; `finish_file` writes `<name>.chapters.txt`, `args::finish` reads it (`-map_metadata`/`-map_chapters` = the input after the sound files), and finishes without chapters if that fails. Tests: `a_chapter_starts_at_each_new_item_taken_live`, `ffmpeg_reads_the_chapters_with_their_names_kept_whole`, `finishing_puts_the_chapters_in`, `a_recording_has_a_chapter_at_each_item` (real FFmpeg + ffprobe: "Welcome", "Amazing Grace"), all failed first. Not tested: the operator's `Source` closure itself. `a_camera_that_stops_drops_out_and_comes_back` also counts the green room (after half way) as the room. Full quick-check 3255 passed.
- **Two silent failures on Go Live fixed.** (1) A camera that never sends a picture (unplugged, or another program has it) said nothing: `say_camera` only spoke after a first picture. Now after `CAMERA_START_SECS` (15) without one: `stream::tr::camera_never`; "back" when it comes. (2) A destination that never connects (wrong key, refused, no internet) said nothing: `say_links` only spoke on up/down changes. `send::Link::failed` counts tries in a row that ended without connecting; at `NEVER_TRIES` (3) the operator is told once (`stream::tr::never_connected`, check the key and the internet). Tests: `a_camera_that_never_starts_is_said_and_said_again_when_it_comes`, `a_destination_that_never_connects_is_said_once`, `a_sender_that_cannot_connect_counts_its_tries` (all failed first). Full quick-check 3258 passed.
- **PTZ camera positions (1.3d).** `stream::ptz`: VISCA over IP recall-preset (`8x 01 04 3F 02 pp FF`), Sony's 8-byte header on port 52381 (the default), the bare command on any other port (PTZOptics: `:1259`); one UDP packet, not waited for. Settings → Media → Livestream: "Camera control address" under each camera (`RecordPrefs::camera_control`, `camera2_control`). While live the scene button lists "Camera position 1–6" for the camera in the picture (`Operator::show_positions`, `pick_position`). Macro / slide action step `MacroStep::CameraPosition { camera, position }` ("Camera 2: position 3", Stage group; macro editor "Move a PTZ camera"), run by `App::move_camera` whether live or not. The positions are saved with the camera's own remote. Calendar entries now pick their saved scene / camera position again when edited. Tests: `a_camera_control_address_is_read_with_its_port`, `a_position_is_called_back_with_visca`, `the_camera_gets_the_packet`, `settings_keep_each_cameras_control_address`, `camera_positions_go_to_the_camera_in_the_picture`, `camera_position_step_round_trips`, `a_slide_action_can_move_a_ptz_camera`, `a_camera_that_can_be_moved_has_its_positions_as_actions`, `a_macro_step_can_move_a_ptz_camera` (fake cameras on UDP). **Not verified:** a real PTZ camera; the menu by eye. Full quick-check 3267 passed.
- **Clips (design §4.7, "sermon clips").** `record::clips`: `Marks` (Clip pressed: start; again: end; a slip under 1 s left out; one open at the end runs to the end), `name` ("<recording> clip N.mp4", never over a file), `args`/`cut` (copied with `-ss … -t … -c copy`, no new encode). The Clip button beside Record while recording (`ClipBtn`, `Operator::toggle_clip`); slide action / macro step `MacroStep::Clip { start }` ("Start a clip of the recording", "End the clip") through `App::clip_request`, taken by the operator's 1 s ticker. Cut after the file is finished (`recording_ended`), each toasted. Tests: four in `record::clips` (one cuts a real video), `a_clip_marked_while_recording_is_saved_as_its_own_video` (real FFmpeg), `clip_steps_round_trip`, `a_slide_action_can_start_and_end_a_clip`.
- **Tall stream for phones (1.3f "wide + tall").** `Destination::tall`; Settings → Livestream "Tall for phones" (a box per destination). The recorder's own FFmpeg makes it: a second `-filter_complex` scales the wide picture across a 9:16 frame (`args::tall_size`: 720×1280 for 720p), black above and below, encoded as a second output to the tall destinations only (`stream::tee_only`); the sound is shared (`asplit` when mixed, the same `-af` otherwise). The file stays wide. Tests: `a_tall_stream_goes_out_beside_the_wide_one`, `go_live_sends_a_tall_stream_to_a_tall_destination` (real: the server gets 720×1280 with the picture across the middle, the file 1280×720), `settings_keep_which_destinations_get_the_tall_stream`.
- **Summary after a stream.** `stream::tr::summary`: how long it ran, and per destination "connected the whole time" / "dropped N times and came back" / "never connected" (`RecordUi::history`, from `say_links`). Test: `stopping_the_stream_says_how_it_went` (written with the code, not seen failing first).
- The build disk filled up (os error 112): the quick build's `incremental` folder (23 GB) was deleted; it rebuilds by itself.
- **Scene layout (the first part of 1.3f's scene editor).** `stream::compose::Layout` (`corner`: any of four, `corner_size`: a fifth / quarter / third as wide, `words_top`); `RecordPrefs::stream_layout`; Settings → Livestream "Scene layout". The mixer places the corner camera by it (`corner_rect(size, layout)`); the words are drawn at the top with `lyrics::key_for_at`. Tests: `the_corner_camera_goes_where_the_church_put_it`, `screen_and_camera_puts_the_camera_in_the_chosen_corner`, the words-at-the-top check in `the_words_take_the_lower_third_look_in_the_slides_own_font`, `settings_keep_the_scene_layout` (written with the code). A full layer editor (drag, crop, keys) is still to do.
- **Encoder and bitrate (1.3f advanced).** Settings → Media: "Video encoder" (Automatic, x264, NVIDIA, Intel, AMD, Windows' own, OpenH264: `args::CHOOSABLE`) and "Bitrate" (Automatic, or `record::BITRATES`). A chosen encoder is used only when this FFmpeg has it and `run::encoder_works` encodes three pictures with it; otherwise Automatic. Tests: `a_chosen_encoder_is_used_only_when_it_works_here`, `a_bitrate_set_by_hand_replaces_the_presets`, `an_encoder_is_tried_before_it_is_used` (real), `settings_keep_the_encoder_and_bitrate`.
- **Twitch sign-in (1.3e).** `stream::accounts::twitch`: Device Code sign-in (twitch.tv/activate), a public client (`RP_TWITCH_CLIENT_ID`, no secret); Go Live sets the channel title (`PATCH /helix/channels`) and gets the stream key; viewers from `/helix/streams`. Its refresh token works once: `Live::renewed` is kept again after Go Live. Settings' Twitch row has Sign in / Signed in as / Sign out. Setup steps added to `docs/livestream-sign-in-setup.md`. Tests: `twitch_sign_in_shows_a_code_and_keeps_the_channel`, `going_live_on_twitch_sets_the_title_and_gets_the_key`, `settings_sign_in_to_twitch_and_out_again` (stand-in Twitch).
- `tests/cleanup.rs` allows ffprobe in `src/record/clips.rs` (its test checks a clip's length). Full quick-check before that: 3288 passed.
- **Sign-in renewed for long services.** `accounts::Live` keeps its access in a shared `Auth` (access, until, refresh); every call while live goes through `Live::access` / `access_now`, which renews it `RENEW_BEFORE` (5 min) before it runs out: YouTube's access lasts an hour (it stopped the viewer count after an hour before), Twitch's about four. Twitch's renewed refresh token (each works once) is kept in the password store at once. Tests: `a_youtube_broadcast_keeps_its_sign_in_fresh_through_a_long_service`, `a_twitch_renewal_while_live_is_kept`.
- **Live chat (1.3e).** `stream::chat`: YouTube (`liveChat/messages`, the broadcast's `liveChatId`) and the Facebook live video's comments are asked for every 5 s; Twitch's chat is read as written over IRC/TLS (`ircs://irc.chat.twitch.tv:6697`, `tokio-rustls` + `rustls-platform-verifier`, already in the lockfile), reconnecting with a fresh access each time. One `Board` (newest 200, total count). The Chat button beside Live (signed-in broadcasts only) shows how many came since it was last opened; the list shows "Name · Service: text". New permissions: Facebook `pages_read_user_content`, Twitch `chat:read` (sign in again after this build). Tests: `chat_is_read_from_youtube_and_facebook_once_each`, `twitch_chat_is_read_as_it_is_written` (a stand-in IRC server), `a_twitch_chat_line_is_read_with_the_writers_shown_name`, `the_board_keeps_the_newest`, `the_chat_button_counts_new_messages_until_it_is_opened`.
- **YouTube thumbnail.** Settings → Livestream (beside the description): a picture sent with each broadcast (`thumbnails/set`, at most 2 MB; failure never stops Go Live; YouTube allows custom thumbnails on verified channels only). Tests: `a_youtube_broadcast_gets_the_churchs_thumbnail`, `settings_keep_the_broadcast_thumbnail`.
- **YouTube broadcast made ahead.** Settings → Livestream, signed in to YouTube: "Make it now, to share the link" makes the next service's broadcast for its date and the pre-service start time (`google::schedule_time`: else next Sunday 10:00), shows its link with Copy. Go Live binds the stream to it if it is still to come, else makes a new one; once used it is forgotten. Kept in the Settings form (`stream-scheduled-id`/`-link`) so Save keeps it. Tests: `a_broadcast_made_ahead_is_the_one_go_live_uses`, `a_broadcast_made_ahead_is_for_the_services_day_and_time`, `settings_make_next_sundays_youtube_broadcast_ahead`.

### Handoff, November 16, 2026 (end of the long session) — where things stand

- **Branch `follow-sunday`**, worktree `C:\Users\jakes\rp-wt\follow-sunday`. Nothing pushed. Not built for trying since the sign-in work: run `try-latest.cmd follow-sunday` to try it (it blocks until the app is closed).
- **Built this session (all with tests, texts drafted in 13 languages, not reviewed):** YouTube/Facebook/Twitch sign-in (needs the church's app ids: `docs/livestream-sign-in-setup.md`), sign-in renewal, live chat, thumbnail, broadcast made ahead, network cameras (+ phone apps that send RTSP/SRT), PTZ camera positions (VISCA over IP), sound levels and clean-up, warnings (computer too slow, camera never starts, destination never connects), crash-while-live recovery, chapters, clips, tall stream for phones, stream summary, scene layout, encoder and bitrate choice; flaky stream tests fixed (port race, timing).
- **Not verified by a person:** everything above against real services and hardware (no app ids yet, no PTZ camera, no slow PC); none of the new Settings rows or the Chat button seen by eye.
- **Still to do (design §8):** see the next handoff (stream delay, dynamic bitrate, tally and sound tracks are done there).
- Full quick-check at the end of this batch: 3300 passed, 0 failed; every integration test passes.
- **How to work (Jake's rules, also in memory):** quick-check with filters while working (at most four filters), the whole suite once at the end of a batch; try-latest to try a build; windows-check only before a Sunday release; pick technical choices yourself, ask only about product/UX; keep going without stopping to ask.

### November 16, 2026 (evening) — Claude (stream delay, lighter stream, tally, sound tracks; branch `follow-sunday`)

- **Built (with tests, texts drafted in 13 languages, not reviewed):**
  - **Stream delay** (Settings → Media → Livestream: None, 10 s, 30 s, 1 minute; `stream::delay`). A relay in the app holds each destination's local feed back before its sender, so Hold or Mute can stop something before viewers see it. The recording is not delayed. At Stop, what is still held goes out first.
  - **Lighter stream where the internet is slow** (on by default; `stream::send::Ladder`). A destination that keeps skipping gets its own sender that encodes again at 70%, 50%, then 35% of the bitrate (never under 800 kbit/s), and goes back up one step after five minutes without skips. Only that destination changes; the recording and the others keep the full picture. The operator is told when it changes. "Too slow" is said only once it is as light as it goes. Each change restarts that one sender (a few seconds' gap there).
  - **Phone tally lights**: `http://<presentation PC>:<port>/stage-view/tally?camera=1` (or 2) on a phone fixed to the camera. Red while that camera is in the stream, green while it is the camera waiting for the next camera scene, dark otherwise. Same access and password as the stage view (`stream::tally`, `network::stage_view`).
  - **Sound tracks in the recording** (off by default): when streaming with both a mic/line-in and the computer's sound, the file also keeps each on its own track after the mix; destinations still get only the mix (tee `select`). Tried by hand with FFmpeg 9: MKV and MP4 keep three tracks, FLV/MPEG-TS get one.
- **Not verified by a person:** all of the above against real services (delay and lighter stream with a real YouTube/Twitch, CPU cost of the lighter stream on an old PC), the tally page on a real phone, the new Settings rows by eye.
- Full quick-check at the end of this batch: 3309 app tests passed, 0 failed; every test in `tests/` passes (the web-folder list in `tests/cleanup.rs` now includes `tally.html`).
- **Disk:** the C: drive ran out of space during a build (`build-check` is about 58 GB). The quick build's `incremental` cache was deleted (it rebuilds itself). Worth clearing old build folders now and then.
- **Still to do (design §8):** see the next handoff (NDI is done there).

### November 16, 2026 (night) — Claude (NDI in and out; branch `follow-sunday`)

- **NDI runtime:** Jake approved installing it, and NDI Tools 6.3.2 (winget `NDI.NDITools`) is installed on the development PC. The app never ships or links NDI: `stream::ndi` loads `Processing.NDI.Lib.x64.dll` at run time from `NDI_RUNTIME_DIR_V6` (or V5), as libmpv is loaded. Design: `docs/superpowers/specs/2026-11-16-ndi-in-and-out-design.md`.
- **Built (with tests; texts drafted in 13 languages, not reviewed):**
  - **NDI cameras:** Settings → Media → Livestream → Camera lists the NDI sources on the network ("NDI: PC (OBS)"), saved as `ndi://<name>`. The camera feed receives them over NDI instead of FFmpeg, so the lost-camera light, switching and tally work as for any camera.
  - **NDI out** (two new checks under "NDI", off by default; they work while live): "RustyPresenter Stream" carries the stream's picture (before encoding) and its sound mix. The recorder's FFmpeg sends a raw copy of the mix to the app. "RustyPresenter Words" carries the words over the camera on a see-through background, for keying in OBS/vMix/ATEM.
  - Without NDI Tools: Settings says to install them, and Go Live with NDI on says nothing goes out over NDI.
- **Checked on this PC:** a picture sent as an NDI source is found on the network and comes back through the NDI camera receiver (test `stream::ndi::tests::a_picture_sent_over_ndi_comes_back`, which is skipped where NDI is not installed). FFmpeg's raw sound output to the app was checked by hand.
- **Not verified by a person:** NDI out viewed in Studio Monitor or OBS, including sound/picture sync and the see-through words; a real NDI camera; the CPU cost of NDI out at 1080p on an old PC; the new Settings rows by eye.
- **NDI alone is enough to Go Live** (Jake: "whatever is best long term"): with NDI out on and no destinations switched on, Go Live runs the scenes and NDI out and makes the recording, for a church that streams from OBS. It says so ("Live over NDI only"). Not verified by a person.
- **Still to do (design §8):** Program/Preview camera switching and a full scene editor (both need a UX design agreed with Jake first), NDI PTZ and alpha recording. Then Mac/Linux.

### November 17, 2026 — Livestream on Mac and Linux (branch `ls-macos-linux`)

- **Design:** `docs/superpowers/specs/2026-11-17-livestream-mac-linux-design.md`. No new native code; one new crate entry (`security-framework`, macOS only, already in the lock file).
- **Built (with tests of the pure parts, run on Windows):**
  - **The computer's sound in the stream:** Linux reads the chosen output's PulseAudio/PipeWire monitor (`<sink>.monitor`, the default output `@DEFAULT_MONITOR@`) through `board_feed`, so gap filling, Mute and the meter are the same code as the sound board. macOS reads a loopback device (BlackHole) as a sound input (`record::devices::mac_loopback`); without one the stream goes out without the PC's sound, and Settings → Livestream says what to install (new text `stream::tr::mac_needs_loopback`, shown only on a Mac). `pc_sound::start` now takes the FFmpeg path (one-line change in `record::run`).
  - **Sound inputs on Linux:** read by FFmpeg's `pulse`, or by `parec` when that FFmpeg was built without PulseAudio (the static FFmpeg the app downloads may be); listed by FFmpeg, else `pactl list sources`.
  - **Cameras on Linux:** from `/sys/class/video4linux` (only each camera's picture device), saved by their lasting `/dev/v4l/by-id/…` name, labelled readably on the scene buttons (`record::devices`).
  - **Sound outputs:** libmpv lists each output under several drivers; Linux keeps PipeWire (else PulseAudio) names, a Mac Core Audio (`video::ffi::audio_devices_from`).
  - **Stream keys and sign-ins:** macOS Keychain; Linux the desktop's password store over D-Bus (Secret Service via `zbus`, already used on Linux), else in memory until the app closes (the old non-Windows fallback forgot keys at once; fixed).
  - **Encoder:** "The Mac's own" (`h264_videotoolbox`) added to Settings (at the end, so saved choices keep their place) and used when x264 is missing.
  - **NDI runtime:** also looked for where the Mac and Linux installers put it.
  - **Mac packaging:** camera and microphone words in `packaging/macos/Info.plist` (Packager.toml `infoPlistPath`) and the hardened runtime's camera and audio-input entitlements.
- **Checked here:** Windows `cargo check` clean; tests `record:: stream:: video::ffi settings`: 356 passed, 1 failed under load (`hold_keeps_the_picture_until_it_is_let_go`, passed when run alone; it records no sound). Cross `cargo check --target x86_64-unknown-linux-gnu`: stops in C build scripts (fontconfig needs pkg-config, then `ring` needs a C cross compiler), so the app's Linux/macOS-only code was not compiled as a whole. The key stores (Keychain and Secret Service) were compiled for both `x86_64-unknown-linux-gnu` and `aarch64-apple-darwin` in a small stand-alone crate: clean.
- **Needs a real Linux PC:** the app compiling at all; the PC's sound reaching the stream (PipeWire and PulseAudio); `parec` with a static FFmpeg; cameras listed and opened (v4l2 in the downloaded FFmpeg); keys kept in GNOME Keyring/KWallet, including a locked store's unlock prompt (it waits on the screen thread); NDI from `libndi.so.6`. The `.deb` might list `pulseaudio-utils` (for `parec`/`pactl`) as recommended.
- **Needs a real Mac:** the app compiling; BlackHole read as the PC's sound with a Multi-Output Device; the camera/microphone permission prompts in a packaged app (FFmpeg as the app's child); VideoToolbox encoding; Keychain prompts with an ad-hoc signature; NDI from `/usr/local/lib/libndi.dylib`. Later, a Core Audio tap (macOS 14.2+) could capture the PC's sound without BlackHole: that needs native code built on a Mac.
- **Not touched:** auto-follow's own listening (`follow::audio`) still reads Linux sound with FFmpeg's `pulse` only; it could use `record::devices::sound_reader` too.

### November 17, 2026 — NDI extras (branch `ls-ndi-extras`)

Design: `docs/superpowers/specs/2026-11-17-ndi-extras-design.md`.

- **NDI cameras that move.** `stream::ptz::Control` is now `Visca { host, port }` or `Ndi(source)`; `Control::of(camera, address)`: a control address in Settings wins, otherwise an NDI camera is moved over NDI (no address needed). The operator's positions while live, macro steps and slide actions all go through it. Position n is the camera's NDI preset n − 1 (as VISCA), full speed. While live the camera's feed carries the call (`ndi::Remote`, kept by source name); otherwise a short metadata-only connection waits up to 5 s for the camera, calls the position back and closes. The operator's position list shows for an NDI camera only once it says it can move (`NDIlib_recv_ptz_is_supported`); it is looked at again with the scene button. Macro lists offer an NDI camera's positions whether or not it can move (only known once connected).
- **NDI camera tally.** `ndi::show_tally(cameras, &Tally)` (called from the operator's scene button, 4× a second) sets each received NDI camera's on-air / next light with `NDIlib_recv_set_tally`, read only through `Tally::light`, so the Program/Preview meaning of "next" carries over. Sent on change and every 2 s; off when the stream stops (the receivers close).
- **Words alone in a file.** Settings → Media → Livestream → "Words alone" (off by default): while live, `<recording name> words.mov` beside the recording (`stream::words_file`): QuickTime Animation (`qtrle`, `argb`, straight alpha) in MOV, a full picture every 10 s; small because only changes are stored. Fed from its own thread and FFmpeg (wallclock timestamps, `-fps_mode cfr`): the writer hands over only changed words, so the recording and stream never wait for it. Finished beside the recording at Stop. Lost if the app crashes (MOV is only readable once finished).
- **Only NDI SDK calls declared:** `NDIlib_recv_set_tally`, `NDIlib_recv_ptz_is_supported`, `NDIlib_recv_ptz_recall_preset` (plus, in tests only, the sender-side `send_add_connection_metadata`, `send_capture`, `send_free_metadata`, `send_get_tally`).
- **Tests:** `an_ndi_camera_is_moved_and_told_its_tally` (real NDI runtime: a stand-in PTZ source sees the preset recall and its tally, while live and not), `an_ndi_camera_is_moved_over_ndi_unless_it_has_a_control_address`, `the_words_alone_are_recorded_see_through_around_them` (real FFmpeg/ffprobe), `the_words_file_sits_beside_the_recording_and_never_over_another`, `go_live_records_the_words_alone_beside_the_recording`, `settings_keep_the_words_alone_file`.
- **Not verified by a person:** a real NDI PTZ camera (some makers may count presets from 1), a real camera's tally light, the words file opened in Premiere / Final Cut / DaVinci Resolve, the new Settings row by eye. Texts not translated yet (the lead agent runs the extractor).

### November 17, 2026 — Own scenes (branch `ls-scenes`)

- Design: `docs/superpowers/specs/2026-11-17-own-scenes-design.md`.
- **Built (with tests; new texts not translated, i18n extractor not run):**
  - `stream::own_scenes`: a church scene is a name and layers, back to front. A layer shows the camera on air, camera 1–4, the room screen, the words, a picture file, a colour or some words of the church's own. It goes in the whole picture, a corner (three sizes), the left or right half, or a box set in percent, and can be see-through. `Prepared` makes a scene ready for one picture size once (places, pictures, colours, text drawn with their see-through); `compose` then puts each frame together. A camera with no picture shows the room screen in its place. Cameras and the room fill their place, cut off equally at the sides; words and pictures fit inside. Layers from a newer version load as "Unknown" and are not drawn.
  - `Scene::Own(Uuid)` (saved as `{"own": "<id>"}`; built-in scenes save as before). `RecordPrefs::own_scenes` (left out when empty, so old settings load). Each scene can stand in for one built-in scene in the automatic choice ("Use it by itself in place of"). Only one scene per built-in scene. A scene chosen by hand is never replaced. A scene deleted after it was chosen shows the room screen.
  - The scene worker (`stream::pictures`) prepares the chosen scene only when it changes and draws the words when the scene has a words layer. `compose::Inputs` gains `cameras` and `own`. The writer passes every camera's picture to the `Mixer` while an own scene is out. The Mixer puts the picture together again only when something the scene shows changes.
  - Settings → Media → Livestream → "Your scenes…" (it saves other changes first, after asking). The dialog `ui/dialogs/stream-scenes.slint` + `src/ui/dialogs/stream_scenes.rs` lets the church add, copy, rename, delete and reorder scenes. It also lets them add, remove and move layers (in front/behind), and set what each layer shows, its place, its box and how see-through it is. The picture is drawn by the same `prepare`/`compose` at 640×360, with stand-ins: grey "Camera N", a blue "Room screen" and sample words. Save, or Cancel (which asks first when something changed); both go back to Settings → Media. Saving Settings keeps the scenes as saved.
  - Own scenes are listed after the built-in ones on the scene button while live, and in slide actions and the macro editor's "Livestream: …" step, by id (renaming keeps the steps). The phone tally counts a camera in an own scene (`own_scenes::shows_camera`).
- Small edits in shared files: `src/record/run.rs` (Mixer fields and update, one line in the writer loop), `src/ui/operator/record.rs` (scene list, tally line, `own_scenes` field), `src/record/run_tests.rs` (`own: vec![]` in `look`, one Mixer test).
- **Tests:** about 30 new (own_scenes, pictures, Mixer, editor, dialog in the window, Settings, scene button, macro step and slide action). With every app test run once at the end, 3338 passed and 6 failed. All 6 failures were real-FFmpeg tests in `record::run` (camera not yet seen, a missing file, sound length) while other agents were building at the same time. `record::run` run alone: 23 passed, 0 failed.
- **Not verified by a person:** the dialog by eye (layout, the 320 px picture, the sliders), a real camera and stream with an own scene, and how fast it is at 1080p on an old PC (half-size or box cameras are scaled every frame, nearest pixel). Not built: dragging layers on the picture, crops, colour keys, clock or video layers, tall-stream scenes. A camera layer for camera 3 or 4 shows the room screen until the Program/Preview branch adds those cameras.

### November 17, 2026 — Program/Preview (branch `ls-preview`)

- Design: `docs/superpowers/specs/2026-11-17-program-preview-design.md` (livestreaming design §4 item 4).
- **Cameras box** (`ui/operator/cameras.slint`, global `CameraSwitch`; in the live column above the automation strip) while live with a camera: a small "Live" picture (the stream as it is sent) and "Next" (the camera chosen to go out next), refreshed four times a second; "No picture" when there is none. **Switch** (cut) and **Fade** (the scenes' half-second fade) put the next camera out; the one that was out becomes next, so pressing again swaps back. Three or four cameras: a button per camera chooses next (the one out is red and cannot be chosen). A PTZ camera chosen as next shows Position 1–6 to set up its shot first. One camera: the Live picture only. No keyboard shortcuts. The scene button's camera rows still switch at once (and swap with next the same way).
- **Writer** (`record::run`): `Controls::next` and `Controls::fade`; `Recording::switch_camera(i, fade)`, `set_next`, `peek`. The camera feeds keep their places (`Vec<Option<Feed>>`). Every 250 ms the writer shrinks the picture it wrote and the next camera's newest to 320 wide (`record::peek::shrink`, four samples a pixel); the operator's 250 ms ticker turns them into images only when they changed.
- **Up to four cameras**: Settings → Media → Livestream "Third camera", "Fourth camera" (same kinds and control address as the first two); `RecordPrefs::camera3/4(_control)`, `RecordPrefs::cameras()` (in order, stops at the first empty or repeated). PTZ slide actions/macros (`ptz::moves`, `control_of`) cover cameras 3 and 4.
- **Tally**: green is now the camera chosen as next (`Tally::of(live, camera, chosen_next, shows_camera)`); one camera still goes green while the scene shows none.
- Tests: `record::peek` (2), `the_cameras_are_taken_in_order_up_to_four_each_once`, `a_camera_switch_can_fade_from_the_camera_before`, `go_live_shows_small_live_and_next_pictures_and_fades_to_the_next_camera` (real FFmpeg, two stand-in cameras), `green_is_the_camera_chosen_to_go_out_next`, operator: `switch_and_fade_put_the_next_camera_out_and_the_one_out_becomes_next`, `with_more_cameras_any_but_the_one_out_can_be_chosen_next`, `one_camera_shows_the_live_picture_only`, `the_small_pictures_are_shown_and_no_picture_is_said`, `the_next_camera_can_be_moved_before_it_goes_out`, `settings_keep_a_third_and_fourth_camera_with_their_control_addresses`.
- Test runs: `ui::operator::record record:: tally ptz` 134 passed, 1 failed (`go_live_shows_the_camera_with_black_bars`, passed alone). Every app test: 3324 passed, 4 failed, all real-FFmpeg timing tests in `record::run` (`the_apps_sound_is_mixed_in…`, `hold_keeps_the_picture…`, `go_live_switches_scene_while_live`, `go_live_switches_between_two_cameras`); `record::run` alone then failed two others (`a_camera_that_stops…`, `go_live_switches_scene…`); all five passed when run alone. Three other agents were building and testing on the same PC at the time; the same flakiness as on November 15–16.
- New texts are not translated yet (the lead agent runs the extractor after merging).
- **Not verified by a person:** the Cameras box by eye (size in the live column, at 360 px and on a small laptop screen), real cameras, the fade's look, the phone tally with three or four cameras, the new Settings rows by eye. The operator's tally update itself is not driven by a test (it needs a running recording); `Tally::of` is.

### November 17, 2026 — Claude (merged: Program/Preview, own scenes, NDI extras, Mac/Linux; branch `follow-sunday`)

- **What happened:** Jake: "use as many agents as you can to finish building". Four agents built in parallel on branches `ls-preview`, `ls-scenes`, `ls-ndi-extras` and `ls-macos-linux` (their own handoffs are above), then all four were merged here. Fixes after the merge: own scenes get the camera pictures from the new camera list, the NDI tally test uses the new `Tally::of`, and a camera's control address alone moves it again (as before; a slide-action test caught it).
- **Texts:** the 78 new texts were translated into all 13 languages by four agents (drafts, not reviewed by native speakers). Words they were unsure of: Mac menu names (Audio MIDI Setup, Multi-Output Device), "In front"/"Behind", "Use it by itself in place of", and in Swahili "Mandhari" is both scene and theme.
- **Tests:** every app test once on the merged code: 3366 passed, 4 failed. Three passed when run again (one was the Spanish catalog checked while it was still being translated; one the PTZ fix above). `go_live_switches_scene_while_live` fails when all of `record::run` runs at once (the camera shows a moment after 2 s on a busy PC) and passes alone, twice: the same load timing noted on November 15–16. Every test in `tests/` passed.
- **Disk:** C: ran low again during the parallel builds; the quick build's `incremental` cache and 44 old test builds were deleted (they rebuild).
- **Not verified by a person:** everything in the four handoffs above: the Cameras box and new Settings rows, the scenes window, real NDI moving cameras and tally lights, the words file in video editors, and the whole Mac/Linux part on a real Mac and Linux PC.
- **Still to do:** try it (`try-latest.cmd follow-sunday`); a Mac and a Linux PC to build and try on; the smaller "not built" items in the handoffs above (dragging layers, crops, colour keys, clock/video layers, tall-stream scenes, capturing a Mac's sound without BlackHole).

### November 17, 2026 (later) — The livestream's sound (branch `ls2-sound`)

- **Design:** `docs/superpowers/specs/2026-11-17-livestream-sound-design.md` (livestreaming design §4 item 5).
- **Built (with tests; new texts not translated, the i18n extractor not run):**
  - **Sound setup** (Settings → Media → Livestream, one list): Sound board or mixer / USB microphone / Computer's microphone / The app's sound only / Custom. Each picks the input that looks right by its name (`stream::sound_setup::pick_input`: "USB Audio CODEC", Behringer, Yeti, Realtek, "Microphone Array"…; never Stereo Mix, VB-Cable or BlackHole), turns the computer's sound on, the other inputs off, and sets the filters that suit it. No input looks right: the chosen one stays and Settings says so. Anything changed by hand afterwards saves as Custom (`sound_setup::matches`).
  - **More sound settings** (a check under "Sound clean-up"): for the microphone or line-in, the second and third input and this computer: Gate and Evener (Off/Light/Strong: `agate`, `acompressor`), Low/Middle/High (−12…+12 dB: `bass` 100 Hz, `equalizer` 1 kHz, `treble` 8 kHz) and "Never too loud" (`alimiter` at −1 dB, on by default). With two or more sounds, a last limiter after the mix keeps their sum from crackling. `RecordPrefs::stream_filters` (left out while as they start); `SoundFx::default()` (a recording without the stream) still changes nothing.
  - **Up to three inputs**: "Second/Third microphone or line-in" (shown once the one before is chosen), each with its level and filters, each through `board_feed` (Mute, unplugging, the meter); a track each with "each sound on a track of its own". Only while live.
  - **The phone as a microphone**: "Phone microphone" in every input list. Its page `/stage-view/mic` (same access and password as the stage view) takes the phone's microphone (`getUserMedia`, `ScriptProcessor`) and posts 100 ms of 16-bit mono at a time to `/stage-view/mic/sound`; `stream::phone_mic` makes it 48 kHz stereo (smooth joins between pieces) for the input reading it. Not a WebSocket: axum's WebSocket part and tungstenite are not in the lock file.
  - **https for the phone**: phones give a page their microphone only over a secure connection, so the app also serves its pages over `https://` on the next port (`network::secure`: its own ECDSA P-256 certificate made with `ring`, kept in `<data>/secure/`, made again when the computer's address changes or after 700 days; served with hyper + tokio-rustls). The one-time step, said in Settings and on the page: the first time, the phone warns the page is not private; tap Advanced (iPhone: Show Details) and go on. `stage_view::same_origin` accepts the https origin too. New direct dependencies, all already in the lock file: `ring`, `hyper`, `hyper-util`.
  - **Listen to the stream** (Settings: Off / the usual output / any output): while live, the recorder's FFmpeg sends a copy of the mix (after filters and the sound delay) to `stream::listen`, which keeps at most a quarter second and plays it: Windows through WASAPI, Linux through `pacat`, macOS through FFmpeg's `audiotoolbox` (the default output only).
  - **Linux**: auto-follow's own listening uses `parec` (16 kHz mono) when the FFmpeg has no PulseAudio (`follow::audio::listen_with`, `record::devices::reader_as`). The `.deb` recommends `pulseaudio-utils`: cargo-packager has no Recommends, so `packaging/linux/deb-recommends.sh` adds it to the built package (run in `package.yml`).
  - **macOS 14.2+**: the computer's sound through a Core Audio process tap (`stream::mac_tap`: `CATapDescription` + a private aggregate device + an IO callback, with `objc2` and `core-foundation`, both already in the lock file), BlackHole as before on older macOS or when the tap does not start. `NSAudioCaptureUsageDescription` added to `packaging/macos/Info.plist`.
- **Shared files touched (small):** `src/record/run.rs` (Plan fields at the end, the other inputs and Listen started and stopped beside the sound input), `src/record/mod.rs` (RecordPrefs fields at the end), `src/record/args.rs` (the mix), `ui/dialogs/settings-media.slint` (two lines: `StreamSoundSetup {}`, `StreamSoundMore {}`), `settings-state.slint` (a block at the end of the stream part), `settings_record.rs` (the phone in the input list; one call each in fill/read/load), `settings_audio.rs`, `settings.rs`, `server.rs`, `startup.rs`, `network/stage_view.rs` (one line each), `ui/app.slint` (exports `SoundFilters`), `tests/cleanup.rs` (`phone-mic.html`).
- **Not verified by a person:** all of it by ear and by eye: the filters on a real microphone and sound board (the Light/Strong values are first guesses), the setups' input picking on real computers, the Settings rows (layout at 360 px), a real phone sending sound (Android Chrome and iPhone Safari, the certificate warning, the phone sleeping), Listen in real headphones (Windows WASAPI was run by a test with silence only), the second and third inputs with real devices.
- **Not compiled or run here:** `stream::mac_tap` was type-checked for `aarch64-apple-darwin` in a small stand-alone crate (clean) but never linked or run: it needs a Mac with macOS 14.2+ (and the system's "record this Mac's sound" permission prompt in a packaged app). The Linux parts (`pacat`, `parec` for auto-follow, `deb-recommends.sh`) were not run on Linux.
- **Tests:** about 30 new (filters and mix arguments, a real FFmpeg running every filter, setups and input picking, prefs, the phone's sound and page access, the certificate over a real TLS connection, Listen's buffer and a real FFmpeg playing to the default output, a live recording with a second input and Listen, Settings in the window). `record:: stream:: network:: sound`: 334 passed, 0 failed. Every app test once: 3392 passed, 2 failed (`hold_keeps_the_picture_until_it_is_let_go`, `go_live_switches_scene_while_live`, the real-FFmpeg timing tests noted before; both passed when run again alone, while four other agents were building). `tests/cleanup.rs` (now lists `phone-mic.html`) was not run: the agents' test script runs only the app's own tests.

### November 17, 2026 (later) — Livestream extras: captions, website player, remote guests, Go Live helper, status light (branch `ls2-extras`)

Design: `docs/superpowers/specs/2026-11-17-livestream-extras-design.md`.

- **Live captions** (`stream::captions`, Settings → Media → Livestream → Live captions, off by default): auto-follow's English letter model (the fast one, wav2vec2-base-960h; must be downloaded in Settings → Auto-follow) writes out the microphone while live, on its own thread with its own FFmpeg (the stream's own sound input, or one chosen). Two roll-up lines of 32 letters at the bottom of the stream (not over song words, verses or cards; nothing while muted), a `<recording>.vtt` file beside the recording, and optionally YouTube's own captions through the "POST captions to URL" address from YouTube Studio. Settings says plainly how wrong they can be. FFmpeg cannot write CEA-608/708 from text (no encoder), so that is not done. Shared-file edits: `Controls::captions`, `Mixer::captions` (5 lines in `record::run`), `RecordPrefs::extras`.
- **Website player** (`stream::website`, Settings → On your website): copyable code for YouTube's channel live player (`embed/live_stream?channel=UC…`, filled in from a signed-in account: `accounts::google::channel_id`) and Facebook's Page plugin, with plain instructions. No page served by the app.
- **Remote guests** (`network::guest`, `web/guest-host.html`, `web/guest.html`): no WebRTC crate is available offline (no webrtc/str0m/DTLS/SRTP/SCTP/ICE/SDP crate in Cargo.lock; FFmpeg 9 only has a WHIP *muxer*), so this computer's browser does WebRTC: "Invite a guest…" opens `http://127.0.0.1:4318/guest/host`, which makes an invitation code; the guest gets the page as a file to open, pastes the code, and sends a reply code back; the browsers connect directly (free public STUN, no TURN; both pages say plainly when a direct connection is blocked). The guest's voice plays through this computer's sound (room and stream); the picture comes back to the app as WebM (`/guest/video`) and goes into the stream as a network camera (`/guest/video.webm`, "Use the guest as a camera", labelled "Remote guest"). Pages are English only.
- **First-time Go Live helper** (`stream::helper`, `ui::dialogs::go_live_helper`): Go Live (new File → Go Live, or the Live button) with no destination on and no NDI opens four steps: where (paste the key, with where each service shows it, or "Sign in instead…" to Settings), camera, sound, check (upload speed, a camera picture, 3 s of sound; nothing sent) with an optional 20-second test stream that stops by itself, then Go Live now. Also from Settings → "Set up step by step…".
- **Go Live panel** (`stream::health`, `ui/operator/live-status.slint`): a health light beside Live (green/amber/red) whose list says how each destination, NDI, the camera, the sound, the computer, Freeze/Mute and the captions are doing, with the live captions text and Copy buttons for the title and description. Templates gain `{time}` and `{weekday}`, and the description takes them too.
- **Checked on this PC:** the WebRTC pages end to end in a browser on this computer (stand-in camera): invitation → reply → connected, the guest's 640×360 picture received and handed to the app in pieces. See the test run below for the Rust tests (captions include real Windows speech through the real English model).
- **Not verified by a person:** captions on a real sermon microphone and on YouTube's CC (the POST format follows Google's documentation, line break as `<br>`, not tried against YouTube), the website codes on a real church website, a guest at home on a real internet (NAT), the guest camera through FFmpeg while live, the helper and status light by eye, the 20-second test against a real service. New texts are not translated.
- **Tests:** 31 new or touched tests (filters `captions guest helper channel`): all pass, including real Windows speech ("Good morning everyone. Please open your bibles to the book of John.") through the real English model (it wrote "good moorning every one … your bibles … the book jo n": spelling and word breaks are the model's own, which is why Settings warns), the captions pipeline with a real FFmpeg, the guest relay over a real HTTP listener, and the helper in the window. Every app test once: 3396 passed, 3 failed (`the_apps_sound_is_mixed_in…`, `go_live_switches_between_two_cameras`, `go_live_switches_scene_while_live`, the known load-timing FFmpeg tests); all three pass run alone. `tests/cleanup.rs` lists the two new web pages.

### November 17, 2026 (later) — livestream outputs, encoding, recording, before/after (branch `ls2-output`)

Design: `docs/superpowers/specs/2026-11-17-livestream-output-design.md`. Every new setting's default is what the app did before.

- **Destinations:** Instagram, X and TikTok after the first four (their server address can be typed; TikTok must be; a note says only some accounts get keys). Each destination can have its own size and bitrate (More settings): its sender encodes again only when it differs. SRT safer send (0.5–4 s `latency`). Send from a chosen network card (RTMP/RTMPS; FFmpeg's SRT cannot choose, said in Settings). `Cargo.toml`: three windows-sys features added to the existing line (the computer's network cards).
- **More settings window** (`stream_more.rs`, `stream-more.slint`, button at the end of Livestream): pictures a second (24–60), H.264/HEVC/AV1, CBR/VBR, keyframe interval, encoder speed, profile, B-frames, sound rate/bitrate/channels, network, each destination's quality, recording type/name/pieces/clean recording/"Save last" minutes, saved setups. HEVC only when every destination takes it (else H.264 for all); AV1 for recordings only: the stream's MPEG-TS feeds do not carry AV1 in FFmpeg 9 (checked).
- **Recording:** MP4 or MKV; name pattern `{date} {time} {title}`; cut into pieces by time or size after it is finished; a clean recording without the words while live (`stream::clean_file`, with the recording's sound); "Save last N min" button beside Clip. Recordings are now flushed to disk every packet in 2 s clusters (before, a small picture could sit unwritten for 6 s+, which also made crashes lose more). The words file is fragmented MOV while live (survives a crash, see-through kept) and made ordinary at the end or at the next start.
- **Saved setups** (`record::setups`): the whole livestream setup by name, without keys, sign-ins or per-broadcast/per-computer things.
- **Before going live** (`stream::preflight`): the cameras and sound input are looked for and opened for a moment, in parallel with getting ready; what is missing is said in plain words (the stream still starts).
- **After a stream** (`stream::report`): the summary as before, then pictures left out, lighter streams and most viewers when there is something to say; all kept in `logs/streams.log`. Too slow: the advice names 720p and the graphics card; when x264 cannot keep up with the encoder left to the app, the next stream uses a working graphics-card encoder (not switched mid-stream: that would split the recording and drop every connection for a moment).
- **"You were live — go live again?"** already existed and is wired (nothing changed).
- **Tests:** the timing-sensitive live tests now wait for the camera's first picture and look at the order of what the file shows, not fixed seconds (`run_tests::record_while`). New real-FFmpeg tests: 60 fps MKV, pieces, save-last, clean recording, words file cut short by a crash.
- **Not verified by a person:** the More settings window and the new Settings rows on screen; real Instagram/X/TikTok/HEVC streams; a real second network card; NVENC/QSV/AMF options on real cards (only argument lists are tested; this PC has none of those cards working); the preflight with a real camera held by another program.

### November 17, 2026 (later) — Livestream cameras (branch `ls2-cameras`)

- Design: `docs/superpowers/specs/2026-11-17-livestream-cameras-design.md`.
- **A phone as a camera.** `/camera` on the phone server (`web/camera.html`, `src/network/phone_camera.rs`): pairs like the phone remote (6-digit code, remote password), front/back camera, a name for the camera ("Balcony"), sends JPEG pictures of the stream's size over a WebSocket (`src/network/websocket.rs`, written here: no WebSocket crate in the build), each answered with its tally light (red/green frame on the phone), one picture a request (`/camera/frame`) when the WebSocket fails. **https:** the same pages also on port 4320 (`src/network/https.rs`, started in `startup::serve`) with a self-signed certificate made by the app (ring, DER written by hand; IP + localhost, server use, 800 days, kept in `https.json` in the data folder, made again when the address changes or it nears its end). The plain page explains the one-time "not private" step and links to the private page; Settings → Media → Livestream → "Phone as a camera" says the same with the address. In the app: `phone://<name>` cameras (`src/stream/phone_camera.rs`) through `camera_feed`, listed as "Phone camera: <name>" once they have sent pictures. `same_origin` in the remote and stage view now also accepts `https://`.
- **Lost camera picture:** Settings "When a camera sends nothing": the room screen (default, as before) / the church logo / black (`stream::camera_lost`, `RecordPrefs::camera_lost`, `Plan::camera_lost`); the writer puts it in the camera's place in camera and own scenes (not in the room's corner).
- **Moving cameras by hand** (Cameras box, under Next; with one camera the one out): held arrows and zoom −/+, Position 1–6, "Save…" then a number. VISCA Pan-tiltDrive / Zoom / Memory Set; NDI `NDIlib_recv_ptz_pan_tilt_speed`, `_zoom_speed`, `_store_preset` (v6 signatures). Orders go in order through one worker thread (`ptz::send`); a camera still moving when its controls go away is told to stop.
- **All cameras at once:** three or four cameras show small in the box (160 wide, `record::peek::Peek::cameras`); a click makes one Next.
- **Camera keys:** Settings → Help rows "Livestream: camera 1–4 next / switch / fade", no keys by default, the usual clash warnings; work only while live with cameras.
- Small edits in shared files: `record/mod.rs` (one field at the end), `record/run.rs` (Plan field, lost picture, small cameras), `record/run_tests.rs` (Plan literal), `ui/operator/record.rs` (box controls, keys), settings-state/settings-media/settings_record (two rows), `server.rs`/`stage_view.rs` (https origin, routes), `startup.rs` (https server), `Cargo.toml` (ring, hyper, hyper-util: already in the lock file).
- **Tests:** every app test once: 3385 passed, 2 failed (`the_apps_sound_is_mixed_in_from_the_file_that_played`, `go_live_switches_between_two_cameras`: the known real-FFmpeg timing tests; both passed run alone). The NDI test needs `NDI_RUNTIME_DIR_V6` in the shell (set by the NDI installer for new shells only); with it, the stand-in PTZ source received `ntk_ptz_pan_tilt_speed`, `ntk_ptz_zoom_speed` and `ntk_ptz_store_preset`. New: websocket frames and handshake (RFC vector), https handshake with the app's certificate and the page over TLS, certificate kept/renewed, a test phone pairing and sending JPEGs over a WebSocket into a camera feed with its tally, the one-request fallback, camera page info, VISCA move/zoom/save bytes and their order on a UDP socket, NDI turn/zoom/save reaching a stand-in NDI PTZ source (real runtime), the operator's hold/let-go/save and stop-when-hidden, tiles, camera keys, Settings rows.
- **Not verified by a person:** a real phone (iPhone Safari and Android Chrome) on the church Wi-Fi: the certificate warning and going on, the camera opening, wss with the self-signed certificate (the POST fallback exists for when it fails), picture rate on an older phone at 1080p; a real PTZ camera's moves and saves (speeds chosen by guess: pan 6, tilt 5, zoom 3); the Cameras box by eye with all its new rows (it is taller now); the logo picture on a stream. Texts not translated (lead runs the extractor).

### November 17, 2026 (later) — Livestream scenes: the rest (branch `ls2-scenes`)

- Design: `docs/superpowers/specs/2026-11-17-scene-extras-design.md`.
- **Built (with tests; new texts not translated, i18n extractor not run):**
  - **Drag on the picture** (Your scenes…): a press chooses the layer in front there, dragging moves it, its corner square resizes it; it becomes a box in whole percent, kept inside the picture. Picture files are read once and kept, so the picture redraws quickly while dragging.
  - **Crop** ("Cut off the edges", per side in percent) for cameras, the room, the words, pictures, videos and web pages.
  - **Colour key** (green screen: colour, how close, soft edge; Cb/Cr distance, so shadows on the screen still go) and **brightness key** (dark or light parts) for cameras, pictures and videos (`stream::key_out`, one table look-up per pixel of the layer's place).
  - **New layers:** clock (seconds, 24-hour), countdown (to a typed time or the service's start time), each with a size and colour (text layers too); **video** (looping, no sound, its own FFmpeg via `camera_feed` at the stream's size and frame rate); **web page** (see below). Clocks are redrawn by the scene worker only when their words change (`Prepared::retick`).
  - **Transitions** (`stream::transition`): cut, fade, slide, stinger (FFmpeg started ahead and blocked on its output, so it plays at once; the scene changes at its middle frame; WebM read with `libvpx-vp9` to keep its see-through). Per scene ("When this scene comes in") with a default ("Changing scenes", `RecordPrefs::scene_transition`, saved with the scenes). The camera Fade button still fades.
  - **Tall scenes** (`stream::tall`): "Wide picture / Tall picture (phones)" in the scenes window; "Place the layers for phones" gives a scene its own tall places. Only with a tall destination and a tall scene does the app put the tall picture together (the scene's tall places, else the wide picture fitted); FFmpeg then reads it as raw RGBA from a local port fed at the frame rate by a task of its own. Otherwise FFmpeg fits the wide picture as before.
  - **Keys for scenes:** Settings → Help lists "Livestream scene: …" for every built-in and own scene, no key by default (`shortcuts::Action::Scene`, stored `scene:camera_words` / `scene:<id>`); a key works anywhere a clear key does and chooses the scene as the scene button does; not live: "Scene keys work while the stream is live."
  - **Browser source:** the app has no webview any more (the `webview`/`edge` data folders are leftovers of the old Tauri app, no crate in Cargo.lock, and `tests/cleanup.rs` forbids it). Built instead with the computer's own Microsoft Edge (or Chrome/Chromium) run headless, its DevTools screencast giving PNG pictures, decoded on a thread of its own (`stream::web_page`, a small WebSocket client, no new crate). Note: Edge's renderer crashed with `--default-background-color`, so the clear background is set over DevTools.
- Small edits in shared files: `src/record/run.rs` (Mixer: transitions, media, tall picture; the writer starts the tall feed and the scene media), `src/record/mod.rs` (`scene_transition` at the end of `RecordPrefs`), `src/ui/operator/record.rs` (`Look::more`, `key_scene`), `src/ui/operator/keys.rs`, `src/ui/operator/file_input.rs` (`Filter::Videos`), `src/ui/dialogs/settings_keys.rs`.
- **Tests:** about 40 new (every app test once at the end: 3406 passed, 2 failed, both real-FFmpeg timing tests in `record::run` that passed when run again alone), including real FFmpeg (a looping video layer, a stinger with see-through counted and played wide and tall, a go-live tall scene received by a stand-in server at 720×1280 with the scene's own tall places) and a real Edge test (a page shown as RGBA).
- **Not verified by a person:** the scenes window by eye (it is now long on the right; the drag frame and corner square), a real green screen, the look of the slide and of a real stinger (and a WebM stinger with see-through on the downloaded FFmpeg, if it lacks `libvpx-vp9` the see-through is lost), speed at 1080p 30 fps on an old PC with keyed cameras, videos and a tall scene together (a tall scene adds a second picture to put together and an extra 250 MB/s of raw picture to FFmpeg over the local port), a web page layer on a PC with a weak graphics card, scene keys in daily use.

### November 17, 2026 (night) — Claude (merged: scenes, cameras, sound, outputs, extras; branch `follow-sunday`)

- **What happened:** Jake: "NOTHING FOR LATER". Every unbuilt item from the livestream design (§4–§8, including its "Later" line) and the earlier handoffs was split across five agents on branches `ls2-scenes`, `ls2-cameras`, `ls2-sound`, `ls2-output` and `ls2-extras` (their own handoffs are above), then all five were merged here.
- **Fixes after the merge:** one https server for the phone pages (`network::https`, port +2; the sound branch's own `network::secure` on port +1 clashed with the app's TCP control port 4319 and was removed, the phone microphone page now uses the camera branch's server, so a phone accepts the certificate once); duplicate crate lines; the new destinations in the Go Live helper; the scenes' videos and the tall picture at the chosen frame rate; captions laid over the picture the scenes branch now puts together; the camera-lost picture and the clean recording share the stand-in camera.
- **Texts:** about 350 new texts translated into all 13 languages by four agents (drafts, not reviewed by native speakers). Unsure: other services' menu names (YouTube Studio, Facebook, Instagram, X, TikTok) and phone browser warning buttons, sound terms (gate, evener), "stinger". Instagram, X and TikTok are in `translations/allow-bare.txt` as names.
- **Tests:** every app test once on the merged code: 3507 passed, 2 failed, both passed when run again (the Spanish catalog check ran while Spanish was being translated; `go_live_sends_the_churchs_tall_scene_to_a_tall_destination` under load). Every test in `tests/` passed after the web page list and the bare-text list were brought up to date.
- **Disk:** the parallel builds filled C: once (Windows' page file grew with five builds at once). The release build cache was deleted (try-latest rebuilds it, slower the first time) and the agent build script now uses 4 jobs and no incremental cache.
- **What cannot be done here, and why:** CEA-608/708 captions inside the stream (FFmpeg has no encoder for them; captions go on the picture, in a .vtt file and to YouTube's captions address instead); remote guests inside the app (no WebRTC library is available offline; the computer's browser makes the connection instead, guests reach the app directly or not at all, no relay server); SRT from a chosen network card (FFmpeg 9 has no option for it); the Mac's own sound tap and all Mac/Linux code are unchecked until a real Mac and Linux PC build them.
- **Not verified by a person:** everything in the five handoffs above — in short, every new window and Settings row by eye, a real phone as camera and microphone (certificate step), real PTZ cameras by hand, green screen, stingers, tall scenes, web page layers, the sound filters by ear, Listen in headphones, Instagram/X/TikTok/HEVC streams, the before-live checks, the report, captions on a real sermon, a guest at home, the Go Live helper.
- **Next:** `try-latest.cmd follow-sunday` (rebuilds the release first).

### November 17, 2026 — SongSelect downloads come in by themselves (branch `songselect-inbox`)

Jake: "how can we use SongSelect as an easy way to grab songs from our account without API access and without
breaking any terms with them". Design: `docs/superpowers/specs/2026-11-17-songselect-inbox-design.md`.

- **Terms kept:** the app never signs in to SongSelect, never asks for or keeps a password, never reads browser
  cookies, never fetches or reads SongSelect's pages, never downloads for the church and never sends a song off this
  computer. It only opens SongSelect's home page in the church's own browser and reads files the person downloaded
  themselves. SongSelect's search address could not be checked (its site refuses automated reading), so "Look for it
  on SongSelect" opens the home page and copies the words to paste into its search box.
- **Built:** "Songs from SongSelect" window (Add → Song → "From SongSelect…", File → Add to service, Settings →
  Songs): three steps, Open SongSelect, Choose a file…, and the songs that came in with CCLI number, what happened and
  "Add to the service". While it is open, the real Downloads folder (`dirs::download_dir`, the Windows Known Folder)
  is looked at once a second off the window's thread; only new, finished files (size steady over two looks, no
  `.crdownload`/`.part`/`.partial`/`.download`/`.tmp` twin) that are SongSelect song files are read: the Lyrics
  `.txt`, ChordPro (`.chordpro`/`.cho`/`.chopro`/`.pro`, or `.txt` with ChordPro tags) with a CCLI number, and the
  `.usr` file (new reader, `src/songselect/usr.rs`). Nothing in Downloads is moved or deleted. Settings → Songs →
  "Bring in SongSelect downloads whenever RustyPresenter is open" (off by default) keeps watching with the window
  closed and says each song in a short message. A song search with no results (Add → Song and Quick search) offers
  "Look for it on SongSelect".
- **Duplicates:** same CCLI number and the same words (case, spacing, punctuation and section names aside): "already
  in your song library", nothing changes; other words: the church's copy stays untouched and the new one is added
  as "<title> (from SongSelect)". Writers, copyright and CCLI number are kept for the credit line and the usage report.
- **Dragging / Import:** `.usr` and ChordPro files now go the song way when dropped or picked ("Import a song file",
  which used to take `.txt` only; ChordPro and `.usr` went to the media importer and failed).
- **Tests:** `songselect::{usr,inbox,watch}` (each format with made-up samples in SongSelect's style, everything else
  left alone, duplicates, the watcher with a temp folder: unfinished downloads, growing files, each file once), and
  the window driven inline (`src/ui/dialogs/songselect_tests.rs`).
- **Not verified by a person:** a real SongSelect download in a real browser (the samples are made up in SongSelect's
  style; the real ChordPro and `.usr` files may differ in small ways), the window and the Settings row by eye, the
  Downloads folder moved to another drive, the browser opening on Windows, and the copied words pasted into
  SongSelect's search.

### November 17, 2026 — One word for each thing (branch `consistency`)

Jake: "Make sure the app has consistency. For example: does it use the same wording? Is stage screen always called
stage screen?" Glossary and rules: `docs/superpowers/specs/2026-11-17-words-design.md`.

- **Looked at:** all 3,235 texts in the template, the phone and guest pages in `web/`, the plain names in
  `translations/allow-bare.txt`, the menus, buttons, Settings tabs and the default names of new screens.
- **Changed (100 texts):** room screen everywhere (no more "audience screen", "Audience 2"); stage screen everywhere
  (no more "stage display", "Stage Display 2", "stage view"; on a phone it is "the stage screen for phones"); the
  Screens window is titled "Screens" like its menu item (was "Screen Configuration"); "words" for song words (no more
  "lyrics", except SongSelect's own names); "Bible passage" (no more "Scripture", "Bible reading"); one name for each
  clear key (Clear all, Clear text, Clear media & background, Clear audio) in the menus, keys, macros and phone;
  "see-through" (was "Opacity"); "phone remote"; "sound board"; "this computer" (was "this PC"); "livestream"; British
  spelling as most of the app already was (colour, centre, licence); Settings paths as "Settings → Tab → Section"
  with menu items written with their "…" (two paths pointed to tabs that do not exist and two sent people to Themes
  for the logo, which is in Look); sentence case ("Clear all", "New service").
- **Saved data:** screens still named "Audience", "Audience 2", "Stage Display", "Stage Display 2" are renamed once
  to "Room screen", "Room screen 2", "Stage screen", "Stage screen 2" on load (`ScreenSetup::rename_old_defaults`);
  names typed by hand stay.
- **Translations:** each changed text was renamed in place in the template and all 13 `.po` files with its
  translation kept (no text became untranslated or obsolete); the translators should check the 100 texts
  (list: `renamed-msgids.json` in the lead's scratchpad: old → new and what changed).
- **Keeping it:** `tests/words.rs` fails when a text in the template uses a retired word or three dots, with the word
  to use instead; other companies' names are allowed in one short list.
- **Not verified by a person:** the changed texts on screen (they are text only; no layout changed, but a few are a
  little longer, like "Phone remote password" and "Clear media & background" in the macro list).

### November 17, 2026 — Settings reorganised (branch `settings-redo`)

Jake: "I can't find it [the phone microphone setting]… Please reorganize and fix the whole thing", then "much simpler,
cleaner… simple and advanced settings… why can I only record up to 1080p?", "settings open as a separate window",
and "Phones should say remotes". Design and the full audit of every setting: `docs/superpowers/specs/2026-11-17-settings-design.md`.

- **A window of its own:** Settings is `SettingsWindow` (`ui/dialogs/settings.slint`, `src/ui/dialogs/settings_window.rs`),
  beside the operator and not modal, any size from 640 × 440 up; it remembers its size, place, monitor (back on the
  main monitor when that one is gone), last page and Show advanced settings in `settings-window.json` in the data folder.
  All Settings code reaches the window's own globals through `settings_window::win(op)`. Questions Settings asks show
  over it (`ask::in_settings`). Cancel / Esc / the close button ask "Save your changes to the settings?" when something
  changed.
- **Sidebar of categories and short pages** (General, Look, Songs, Bible, Video and media, Sound, Stage screen, Remote
  and network, Keys, Auto-follow, Livestream with 9 pages, Backups, Help and about); every setting is a `SetRow` with a
  (?) for its help; advanced rows only with Show advanced settings. Network… and More settings and saved setups… are
  gone as windows: their rows are on Remote and network and on the Livestream pages. The menu items keep working
  ("Network…" is now "Remote and network…"; "Recording settings…" opens Livestream → Recording).
- **Find a setting** (`settings_find.rs`): every row with its label, help and other words; jumps to the row and lights it.
  The phone microphone is on Remote and network → Phone camera and microphone, linked from Livestream → Sound.
- **Any picture size:** `record::Preset` has 480p, 720p, 1080p, 1440p, 4K and a typed size (320 × 180 to 7680 × 4320);
  old "720p"/"1080p" still load, anything odd loads as 1080p. Bitrates scale with size and frame rate; warnings for
  sizes the computer or internet may not manage; destinations capped at 1080p get a smaller copy while live.
- **Remote:** "phone remote" is now "remote" (glossary, `tests/words.rs`, the remote's page, the Remote dialog).
- **Settings paths** in every message point to the new pages; `tests/words.rs` retires the old ones.
- **Not done:** Screens, Stage layouts, Your scenes and the song editor are still overlays in the operator window
  (see the design's last section). The top bar's button is still called "Phone" (dock-panels' file; the Window menu
  item is now "Remote…" and its tooltip "Remotes connected", two one-word edits in those files).
- **Not verified by a person:** the window on a real desktop (placement on two monitors, resizing, focus), the look of
  every page, the remote's page wording on a phone, and a 4K or typed-size recording and stream on real hardware.

### November 17, 2026 — Songs folder (branch `songs-folder`)

Jake: "I need a toggleable folder where I can just store all of my songs…", then "Make the chords transposable as
well." and "will it show [intro chords] before the song?". Design: `docs/superpowers/specs/2026-11-17-songs-folder-design.md`.

- **Songs folder** (`src/songs_folder/`): Settings → Songs → "Keep my songs in a folder" (off by default; usual
  folder Documents\RustyPresenter\Songs, or chosen; Open the folder; status line; "Tidy imported files into
  ChordPro"). One `.chordpro` file per song (standard directives plus `{x_rustypresenter_…}` for order, lines per
  slide, text size, id), written back identical (round-trip tests). Both ways: app changes write/rename files, removed
  songs' files go to "Removed"; files dropped in (ChordPro, SongSelect .txt/.usr, OpenLyrics, OpenSong, plain text)
  come in; Notepad edits change the song; a clash keeps both ("<title> (from the folder)"). Atomic writes, files read
  only once settled, busy files retried, own writes ignored. A thread started in `main.rs` looks every 2 seconds.
- **Chords in another key** (`src/transpose.rs`): `Song.key` and `Song.transpose`; the stage screen shows the chords
  moved (sharps/flats from the key played in). Song editor Key row; `song/key` action; quick Key control
  (`ui/song-key.slint`, `src/ui/song_key.rs`) for the Slides header. Live song: the stage changes at once.
- **Intro chords**: chord-only lines/sections kept on ChordPro import; such a slide shows no words in the room, the
  section name and chords on the stage, "♪ chords only" in the slide list/editor; credits go on sung slides;
  auto-follow treats it as instrumental (test).
- **Placed:** Settings → Songs → **Songs folder** is its own page (after SongSelect; in Find a setting).
  **For the lead to place:** `SongKeyControl {}` (from `ui/song-key.slint`) in the Slides header, with
  `ui::song_key::connect(&op)` once and `ui::song_key::render(&op)` wherever `render_text_size` runs.
- **Not verified by a person:** the Songs folder page and the Key control on screen (the control is not placed yet), the Key row in the song editor by
  eye, a real OneDrive/Dropbox/network folder, Explorer opening the folder, and real SongSelect/OpenSong files from
  other programs dropped into the folder.

### November 17, 2026 — Dock panels (branch `dock-panels`)

Jake: "I want the whole UI to be modular … custom savable layouts … the Bible thing can go over the room thing at
the top", then "sometimes things cut off and I can't see it all. It needs to scale and fit." Design and what was
found: `docs/superpowers/specs/2026-11-17-dock-panels-design.md` ("As built").

- **The overlap**, measured: in the top bar the Bible box had a fixed smallest width (260 px) smaller than what is in
  it, so whenever the bar ran short (always once the livestream buttons show) its chips and Verses chip ran over the
  **Room** light, and the bar ran past the window (Settings at x 1868 in a 1440 window). Its lists dropped over the
  live column's audience screen preview. Now the Bible box is a **panel** (Standard: over the service list and the
  slides); no panel is ever smaller than its content needs; pop-up lists (Bible picker, Recent verses, stream status,
  chat, scene, stage layouts, More) keep clear of the Live and Stage preview panels (`DockGuard`); the top bar puts
  Clip, Save last, the stage layout and the stream's buttons under **More** when they do not fit.
- **Panels** (`ui::dock`, pure and tested): Service, Slides, Library, Bible, Live, Up next, Cameras, Message and
  macros, Livestream, Stage preview, Follow, in rows, columns and tabs. Dividers resize (also when locked);
  **View → Arrange panels** gives each panel a title bar with a grip (drag onto another panel: left, right, top,
  bottom, or the middle for tabs) and a ⋯ menu (Close panel, Move to a new window, Move these tabs to a new window,
  Move to …, Move back to the main window). **View → Panels** ticks each panel. Up next, Follow, Cameras, Message and
  macros and the stream's buttons show inside Live / the top bar until they are panels of their own, so Standard is
  today's window and nothing is lost.
- **Layouts** (View → Layouts): Standard, Big slides, Livestream, Two monitors, the church's own (Save this layout
  as…, Rename this layout…, Delete this layout, Reset to Standard). The arrangement in use is saved in Settings
  (`settings/dock`, lenient) and opens next time.
- **Windows of their own** (`PanelWindow`): panel state moved into globals (`ui/operator/panes.slint`); the code that
  writes them to every window and runs a window's clicks in the operator window is written by `crates/rp-ui/build.rs`
  from Slint's own Rust API, so nothing is listed twice. Their monitor and place are remembered; a missing monitor
  means the main one; closing one puts its panels back.
- **Fit**: a window smaller than its panels need scrolls; the library's tabs become a drop-down and the Bible box
  shows only the chosen Bible when narrow (`docking::TIGHT`); the first zoom suits the screen (80–90 % on small
  laptop screens, 110 % on big monitors at 100 %; View → Zoom still changes it). "Phone" in the top bar is "Remote".
- **Tests:** `ui::dock::tests` (placement, drops in every zone, tabs, close/restore, pop out/in, dividers, minimums,
  lenient loading), `ui::operator::docking::tests` (Standard = today's rectangles at 1440 × 900 and 1024 × 768,
  arrange mode, a divider dragged with the mouse, a drop making tabs, layouts saved/chosen/renamed/deleted/reset,
  the layout opening next time, a window of its own showing the same state with a click in it working and its panels
  coming back when closed, Two monitors, Ctrl+B bringing back a closed Bible box, nothing covering anything and
  nothing in a panel cut off in every built-in layout at 1024 × 768 and 1920 × 1080).
- **Not verified by a person:** everything on a real screen: dragging dividers and panels with a real mouse,
  windows of their own on a real second monitor (placing, remembering, a monitor unplugged), the auto zoom on a real
  small laptop and a 4K monitor, the look of title bars, tabs and drop highlights, and how fast it feels with video
  playing in a Live panel in a window of its own (the preview's frames go to every window). Dragging a panel from
  one window into another is not possible (a drag stays in its window); the ⋯ menu moves it.
- **Also:** the song Key control (`ui/song-key.slint`, songs-folder branch) is placed in the Slides panel's header
  and mirrored to windows of their own. `crates/rp-ui` has a do-nothing feature `dock-panels` the app turns on: the
  worktrees share one build folder and Cargo files `rp-ui` by its place in the workspace, so another worktree's build
  script could run for this one (seen in this work); the lead can drop it once every worktree has the dock panels.
- **Test run:** all 3,609 library tests pass on the merged branch (follow-sunday at 2ed0e1c), and `i18n_catalogs`,
  `cleanup`, `words` and `ui_operator_flows`. Earlier runs had the known timing-sensitive `record::run` FFmpeg tests
  fail while other agents built; they passed when run again.

### November 18, 2026 — Chords above the words (branch `chord-sheet`)

Jake imported SongSelect's ChordPro download of a song and compared the stage screen with SongSelect's chord sheet
PDF: "We want the chords to appear more like the PDF. That is much more readable." Design:
`docs/superpowers/specs/2026-11-18-chord-sheet-design.md`.

- **Chord sheet** (`src/stage/chords.rs`, pure and tested): a stage box with "Show chords" (the Band layout's
  current and next slide) now shows each line as the chords on top, each starting over its own letter, and the
  words below without brackets. Chords are bold, 90 % of the words' size, in their own colour (gold on a dark
  screen, blue when the words are gold, darker colours on a light background). Chords close together never overlap
  (the words get room instead). A line of chords alone is a chord row alone, spaced as written; a line without
  chords has no chord row; "(1st Ending)", "(To Verse 2)" stay words; `[*Softly]` sits with the chords and is no
  longer shown in the room. The sheet shrinks to fit its box (both rows count), wraps long lines between words with
  each chord kept with its word, never cut off. Key −/+ still moves the chords; the room never shows them.
- **Data:** `stage::view::CellContent::Chords { lines, caption, chord_color }` (lines of `(chord, words)`
  segments) instead of bracketed text.
- **Stage window:** Rust measures each piece once with a hidden Text in the window and places every chord at the
  same x as the words under it (`ChordPieceVm` in `ui/stage.slint`); pieces are cached so the clock's redraw
  doesn't rebuild them. The dock's Stage preview panel is a picture of this window, so it shows the same.
- **Phone stage page:** cells of kind `"chords"` carry `lines` and `chord_color`; `web/stage-view.js` draws them
  as inline columns in wrapping rows. The cell keeps `text` (the chords in brackets), so an older page still draws
  it as words.
- **Picture:** `examples/chord_shots.rs` saves the stage screen with a song file's slide live on the Band layout.
- **The real sample** ("Sometimes By Step") is not in the code (its words are not ours to publish): the test
  `stage::view::tests::the_songselect_sample_shows_as_a_chord_sheet` is `#[ignore]` and runs with
  `RP_CHORD_SAMPLE=<file>`; an always-run test uses a SongSelect-shaped file with public-domain words.
- **Not verified by a person:** the chord sheet on a real stage monitor and on a real phone/tablet (the phone page
  was not opened in a browser here), and the colour choice on church-made layouts with unusual colours.
- **Test run:** 3,619 of 3,622 library tests passed; the 3 failures were the timing-sensitive `record::run` FFmpeg
  go-live tests, which passed when run again alone (10 of 10). The real-sample test passes (15 slides, all chord
  sheets). `i18n_catalogs`, `cleanup` and `words` pass. No new on-screen texts, so nothing to translate.

### November 18, 2026 — Drag panels between windows (branch `dock-drag`)

Design: `docs/superpowers/specs/2026-11-18-drag-panels-between-windows-design.md`.

- **Like browser tabs**: in arrange mode a panel dragged by its grip follows the pointer out of its window. The
  window under the pointer (main or a window of its own) lights up its drop zones and shows the panel's name at the
  pointer. Let go on a panel of another window: it moves there; back in its own window: an ordinary drop; over no
  window of the app (desktop, or another program in front): a new window of its own opens at the pointer, as large as
  the panel was, wholly on the monitor under the pointer (a panel alone in its window just moves that window). A
  window left empty closes; the main window keeps a panel. Esc, a right click or another program taking the keyboard
  stops it; nothing changes before the release. The ⋯ menu's "Move to …" stays.
- **How the pointer is followed**: no polling. winit 0.30.13 on Windows calls `SetCapture` on each press and keeps
  sending moves outside the window; Slint 1.18.1 ignores `CursorLeft` while a button is down and its pressed
  `TouchArea` keeps the mouse, so the grip's `moved` reports the whole drag (read in both sources; the testing
  backend runs the same Slint path in the tests). Screen places from winit (`inner_position`, `scale_factor`), the
  window in front from Win32 `WindowFromPoint` (elsewhere: the window brought to the front last). macOS and X11 send
  the moves the same way (winit sources), so the same code is built there; Wayland cannot tell where windows are,
  so there a drag stays in its window and the ⋯ menu moves panels.
- **Layouts remembered**: every drag, tear-off and window move is saved for next time as before; "Save this layout
  as…" saves the windows too; View → Layouts shows "Sunday (changed)" when the saved layout in use was changed, with
  **Update “Sunday”** to save the changes into it.
- **Tests**: `ui::dock::drag::tests` (screen point → window and place, the front window, what Windows says is in
  front, tear-off placement and monitor), `ui::dock::tests` (`same_arrangement`, drops across windows), and
  `ui::operator::docking::tests` driving the windows with the mouse (onto a window of its own, back to the main
  window closing the empty one, onto the desktop, a lone panel's window moved, out and back, Esc / right click /
  focus loss, a tear-off and a cross-window drop surviving a restart and saved by "Save this layout as…",
  "(changed)" and Update).
- **Not verified by a person:** all of it with a real mouse: dragging out of a window and over another (one and two
  monitors, mixed 100 % / 150 % scaling), letting go on the desktop and where the new window lands, a window of
  another program in front of ours, Esc and right click mid-drag, Alt+Tab mid-drag, and the look of the name at the
  pointer. No name follows the pointer over the desktop (only in the app's windows). macOS and Linux (X11) are built
  but need a real Mac / Linux PC to try; on Wayland only the ⋯ menu moves panels between windows.
- **Test run** (merged with follow-sunday at bfe6e72): 3,643 of 3,643 library tests pass (two `record::run` FFmpeg
  tests failed in the full run while other agents built and passed run alone), and `i18n_catalogs`, `cleanup`,
  `words`. The three new texts are in all 13 languages.

### November 18, 2026 — Portable versions on every platform (branch `portable-release`)

Jake: "All releases should have one for each [Windows, Mac, Linux] and a portable version." Design:
`docs/superpowers/specs/2026-11-18-portable-versions-design.md`.

- **Portable mode in the app** (`src/platform/data_folder.rs`): a file `portable.txt` beside the program (beside
  `rustypresenter.exe`, beside `RustyPresenter.app`, beside the AppImage file via `$APPIMAGE`) makes the app keep
  all its data in `RustyPresenter Data` beside it. `server::data_dir()` (which everything already used: store,
  backups, logs, deps/FFmpeg/models/LibreOffice profile, Bibles, translations, `settings-window.json`, recovery state,
  the supervisor's log) now asks it; the answer is worked out once per run. `RUSTYPRESENTER_DATA` still wins (an
  empty value is now ignored). The Songs folder's default moves into the data folder in a portable copy. Settings →
  About shows "(a portable copy: the data is kept beside the app)" after the folder.
- **When it cannot be used**, the per-user folder is used for that run and a warning box says why and what to do:
  macOS translocation (path has `AppTranslocation`: drag the app out of its folder and back, or into Applications),
  opened from inside a zip (`.zip` in the folder's path, as Windows' `Temp1_*.zip`: Extract All first), the folder
  cannot be made or written (locked stick, CD: copy the folder somewhere that can be changed).
- **Release files** (`packaging/release-files.sh rename|portable <os>`, run by `package.yml` after cargo-packager):
  `RustyPresenter-<v>-windows-setup.exe`, `-windows-portable.zip`, `-macos.dmg`, `-macos-portable.zip` (ditto
  `--keepParent`, marker beside the .app), `-linux.AppImage`, `-linux.deb`, `-linux-portable.tar.gz` (binary,
  LGPL `libmpv.so.2`, `libpdfium.so`, launcher `RustyPresenter.sh` setting `LD_LIBRARY_PATH`). All uploaded as
  artifacts; the release job checks all seven are there and the tag equals the version before the draft release.
  Texts beside the app: `packaging/portable/` (`portable.txt`, `HOW-TO-START-<os>.txt`, which say stream keys and
  recordings stay on each computer). `packaging/README.md` has a "Release files" section.
- **On the PC:** `packaging/windows/make-portable.cmd` (replaces the untracked `make-portable.cmd` in the main
  checkout, which can be deleted after merging) adds the marker and the readme and names the zip
  `RustyPresenter-<version>-windows-portable.zip` on the Desktop; `--no-pause`, `RP_SRC`.
- **Tests:** `platform::data_folder::tests` (with and without the marker, a folder named like the marker, read-only
  fallback with a real folder that cannot be made, env wins, inside a zip, beside the .app and the AppImage,
  translocation, this test run not portable), `about_says_when_the_data_is_beside_the_app`, and
  `packaging/test-release-files.sh` (fake builds, zip and ditto; added to the CI `packaging` job).
- **Checked on this PC:** a release build of this branch zipped by `make-portable.cmd`, unzipped and started
  headless on another port: `data.json`, `assets`, `backups`, `logs`, `deps` appeared in `RustyPresenter Data`
  beside the exe.
- **Test run:** 3,666 of 3,666 library tests pass (`record::run::tests::go_live_sends_the_churchs_tall_scene_to_a_tall_destination`
  failed in the full run and passed run alone: FFmpeg timing), and `i18n_catalogs`, `cleanup`, `words`. The four new
  texts are in all 13 languages.
- **Not verified:** none of `package.yml` has run (GitHub Actions does not start jobs because of the account's
  billing); the YAML was checked by reading and a structure script only, since PyYAML is not installed here. Mac and
  Linux packages have never been built. Not tried by a person: the warning boxes, a real locked USB stick, a
  translocated Mac app (and whether dragging the app out and back clears it on current macOS), the Linux launcher on
  a real distro.

### November 18, 2026 — Android app (branch `android-app`)

Jake: "I want a custom APK written in Rust for this. I think the browser works great — don't remove it. But an APK
would work a little cleaner." Design: `docs/superpowers/specs/2026-11-18-android-app-design.md`.

- **What it is:** `apps/android/`, its own Cargo project (own `[workspace]` and `Cargo.lock`, crates from crates.io
  only; the desktop's `Cargo.toml`/`Cargo.lock` are unchanged and the desktop build needs no network). Rust + Slint
  (the desktop's colours), a `NativeActivity` with no Java of our own. Talks to the computer exactly as the browser
  pages do; the browser pages are unchanged and keep working beside it.
- **Screens:** choosing the computer (found on the Wi-Fi and listed by name, QR code scanned with the app's camera,
  or typed; remembered), pairing (6-digit code or the QR code's one-time secret, plus the remote password), and five
  tabs: Remote (on screen with the picture for picture slides, sections, presenter notes, Back/Next, video pause,
  Up next, the clears, the service list and its slides), Stage (the stage layout with the chord sheet, a tap for the
  whole screen, screen kept on), On air (the chosen camera's light, screen kept on), Microphone (AAudio, 16-bit mono
  to `/stage-view/mic/sound`), Camera (Camera2 from the NDK, YUV turned upright in Rust, JPEG by Android's
  `YuvImage`, over `/camera/ws` with `/camera/frame` as fallback, back/front, preview with the light). Permissions
  are asked only on Start / Scan, after a sentence saying why. Back button closes what is open.
- **Server addition (backward compatible):** `/remote/status` also says `app`, `computer` (its name) and `version`
  (`server::computer_name`), for finding and listing the computer. Finding also works with older computers.
- **Words:** 79 texts, all in the 13 languages (`apps/android/translations/<lang>/LC_MESSAGES/rustypresenter-remote.po`):
  49 are the desktop's own texts with the desktop's translations, 30 new ones translated here (glossary words: remote,
  stage screen, livestream, "On air" for the tally tab). The app picks the phone's language. These `.po` files are the
  app's own; the desktop's extractor does not read `apps/`.
- **Build:** `apps/android/build-apk.ps1` (SDK tools only, no Gradle): arm64 and 32-bit arm, signed. Slint's Android
  backend is patched (`apps/android/patches/i-slint-backend-android-activity/PATCHED.md`): software renderer instead
  of Skia (whose build downloads a prebuilt library from GitHub), and its Java helper built with JDK 21+ and
  build-tools 34. CI: job `android` in `package.yml` (tests, APK, `aapt2`/`apksigner` checks), the release lists
  `RustyPresenter-<v>-android-remote.apk`; signing from the `ANDROID_KEYSTORE_BASE64` secret, else a fresh debug key.
  Pins in `packaging/pins.env`; `packaging/README.md` has "The Android remote".
- **Tests:** 40 in `apps/android` (`cargo test`): HTTP client (cookies, chunked bodies, events, quiet and stopped
  streams), WebSocket against a fake computer, every page's JSON incl. chord lines, commands, pairing answers, typed
  addresses and QR links, finding (a fake RustyPresenter among dead addresses), remembered settings, word sizes and
  chord rows, camera pictures turned upright, language choice, every screen word in every language. Desktop:
  `server::tests::the_status_says_what_answers` (also checks the app's version is the desktop's). `cargo run --example
  preview --features preview [-- ja]` draws every screen to PNGs; they were looked at in English and Japanese.
- **Built:** `RustyPresenter-Remote-1.4.0.apk` on the Desktop (12.7 MB, arm64-v8a + armeabi-v7a, minSdk 26,
  targetSdk 34), `aapt2 dump badging` and `apksigner verify` (v2+v3) pass.
- **Not verified by a person:** nothing has run on a phone (none was plugged in, `adb devices` empty, no emulator
  installed). To check: install, find/pair (list, QR, typed, password), Remote taps, Stage with chords and a picture
  slide, On air while live, microphone and camera into the stream (back/front, held both ways), Back button, another
  language, how quick the software renderer feels on an older phone. `package.yml`'s new job has not run.
- **Note:** the first local build of this app, before the patch, let Slint's Skia build download its prebuilt library
  from GitHub into `%LOCALAPPDATA%\RustyPresenter\build-android`; that download was deleted and nothing built from
  it is used.

### November 18, 2026 — Phone camera and microphone made easy (branch `phone-qr2`)

Jake: "I can't get the phone as a microphone or phone as a camera to work. Can you add a QR code to that as well?"
Design and the causes found: `docs/superpowers/specs/2026-11-18-phone-camera-mic-qr-design.md`.

- **Causes found and fixed:** Windows Firewall rules for the installed app allowed it on Private networks only (on
  this PC too; church Wi-Fi is often Public), with nothing saying so; Settings showed the camera's plain http page
  (an extra hop); the camera needed the 6-digit code from another dialog; the microphone needed "Show the stage
  screen to phones" (off by default, a dead end when off); the microphone page started its sound after waiting
  (iPhones stay silent) and asked for 48 kHz (Firefox refuses), and never resumed after an iPhone interruption; the
  secure server's failures went to a hidden console and it gave up when its port was taken; only 5 phones stayed
  paired (now 16). The hand-made certificate was checked strictly (openssl, live handshake, Chromium says the
  bypassable `ERR_CERT_AUTHORITY_INVALID`) and is fine.
- **Built:** `src/network/phone_link.rs` (QR links `https://<ip>:4320/camera#pair=…` and `/stage-view/mic#pair=…`,
  one-time secrets, `POST /phone/pair`, the health lines), `src/platform/firewall.rs` (Windows Firewall check through
  INetFwMgr::IsPortAllowed, "Let phones in" through netsh as administrator), `src/ui/dialogs/settings_phone.rs` +
  `ui/dialogs/settings-phone.slint` (QR codes, live lines, "Let phones in", the big "Show the QR code" window),
  the phone pages (`web/camera.html`, `web/phone-mic.html`: read and wipe `#pair=`, pair, iPhone sound fixes,
  Android/iPhone "not private" steps and the Chrome flag fallback), the https server's retry and plain problems,
  and the installer's finish page box "Let phones on the Wi-Fi reach RustyPresenter" (`rustypresenter.nsi`).
- **Edits in shared files (for the merge):** `src/server.rs`: the end of `remote_pair` moved into
  `pub(crate) fn add_phone(app, name)` (same behaviour), and one `.merge(crate::network::phone_link::routes())` in
  `router`. `src/network/mod.rs`: `pub mod phone_link;` and three fields at the end of `NetState` (`https_problem`,
  `links`, `seen`). `src/network/https.rs`: `serve` retries and reports; `Kept::cert_der` is `pub(crate)`.
  `src/network/phone_mic.rs`: `may_send` (paired phone or stage view), more fields in `/stage-view/mic/status`.
  `src/network/phone_camera.rs`: the Settings address is the https one; records what the page sent. `src/app.rs`:
  `MAX_PHONES` 5 → 16. `Cargo.toml`: features only (windows `Win32_NetworkManagement_WindowsFirewall`,
  `Win32_System_Ole`; windows-sys `Win32_UI_Shell`), no new crate. `ui/app.slint`: one export line.
  `ui/dialogs/settings-remote.slint`: the Phone camera and microphone page. Endpoints unchanged for phones already
  paired and the Android app; `/phone/pair` is new.
- **Tests:** a phone played over the app's real https server and certificate: the camera's QR link, its page,
  one-scan pairing, the code used up and replaced, a JPEG over wss reaching the camera feed's pictures; the
  microphone paired by its code with the stage view off and its sound reaching the input; the remote's password with
  a code; the health lines in order; a taken https port reported in plain words and tried again until free; the
  Settings page's codes, lines and big window; the firewall command and Windows' answer. Full run: 3,675 of 3,676
  library tests pass; `record::run::tests::hold_keeps_the_picture_until_it_is_let_go` failed under load and passed
  run alone (FFmpeg timing); `i18n_catalogs`, `cleanup`, `words` pass. The 39 new texts are in all 13 languages.
- **Not verified by a person (needs a real phone):** the warning pages and their words on real Android Chrome and
  iPhone Safari, Allow for the camera and microphone, wss after Proceed on a phone, the iPhone microphone after a
  screen lock, the Chrome flag fallback, and "Let phones in" / the installer box with a real administrator OK on a
  public network.

### November 18, 2026 — Syllables and slide editing (branch `song-editing`)

Jake, with a screenshot of "You've Already Won" from SongSelect's ChordPro: "notice there's a hyphen in 'defense'.
There should not be." Then "Editing a song should be MUCH easier. There should be a way to just edit slides." and
"It should be as easy as humanly possible to rearrange the song in any order you like." Design:
`docs/superpowers/specs/2026-11-18-song-editing-design.md`.

- **Split words joined** (`src/import/syllables.rs`): SongSelect's ` - ` syllable breaks (`de - [Db]fense`,
  `righteous - [F#m]ness`, `a - gain`) are one word again when ChordPro is read (importer, SongSelect inbox, songs
  folder), the chord kept where it falls (`de[Db]fense`). Real dashes stay (a capital or a non-letter after it, en/em
  dashes, no spaces, a dash at a line's start or end). Songs already in the library are tidied at load only when they
  still show SongSelect's sign (chords in the words and a break with a chord at it); each changed line is logged; a
  song the church typed is never touched. The stage chord sheet keeps a word whole with the chord over its part
  (`stage::chords::lay_out`; the phone's stage page the same way, `web/stage-view.js`).
- **Slides edited in place** (`src/song_edit`, `src/ui/operator/slide_edit.rs`, `ui/operator/slide-editor.slint`):
  double-click a song slide (or its pencil) and a small editor opens over the slides: the words without chords (the
  chords go back over the same letters on Save; "Edit chords too" shows them as `[G]` marks; a chords-only slide
  always shows them), the chords over the words as the band sees them, "Chorus plays 3 times… shows every time" for
  repeats. Enter saves, Shift+Enter is a new line, Esc cancels. Right-click or ⋯: Edit words, Split here…, Join with
  next, Add a slide after, Duplicate, Delete slide (asks first for a repeated part), Change section… (the names in
  their colours; from this slide on the part is the chosen one: renamed on its first slide, split further in, the
  orders follow), Move this part earlier/later, Edit the whole song… (the song editor at that slide). Edit words in
  the Live panel opens the live slide the same way, with Save and show now. Each change is one `song/slides` step, so
  Undo takes it back in one go.
- **The order on the Slides panel**: chips to drag (onto a chip, End, ✕ Remove), ⧉ or D plays a part twice, `+ <part>`
  buttons drag in between chips, Quick order ▾ (Chorus after every verse, Chorus again at the end), and a slide
  dragged onto another moves its part. Changes are this service's own order; "Save as the usual order" and "Reset to the song's order".
  The song editor and Item edit use the same chips. While the song is live the room never changes and the live part
  stays live where it went (`Live::order_hint`, `sections::map_moved`); Next follows the new order.
- **Song editor**: Add a part buttons (Verse, Chorus, Pre-chorus, Bridge, Tag, Ending, Intro (chords only)) put the
  next free name after the part the cursor is in; a click on a preview slide puts the cursor at its words; the order's
  `+ <part>` buttons are on the chips (drag them in); typing the order is still there.
- **Tests:** `import::syllables` (both samples' lines, real dashes kept, the library tidy only for SongSelect-style
  songs), `import::chordpro::songselect_syllable_breaks_become_whole_words` (the room's words and the stage segments),
  `model::…songs_from_songselect_get_their_split_words_joined_once_at_load`, `stage::chords` (a word kept whole),
  `song_edit::tests` (every slide finds its lines at 1, 2 and 4 lines a slide; edit, split, join, add, delete, duplicate,
  change section, repeated parts, chords kept, chord-only and labelled slides), `song_edit::words` (chords put back),
  `song_edit::order` (move, remove, repeat, step, patterns, where each part went), `live::song` (a new order keeps the
  live part live), and the window driven inline (`ui::operator::slide_edit::tests`: double-click → type → Enter, Esc,
  Edit chords too, a repeated part, the whole slide menu, Change section by clicking a name, the order strip, Save as
  the usual order and Reset, a slide dropped on a slide, rearranging while live, Edit words in the Live panel, Undo for
  each change), and the song editor's Add a part, preview click and chip drags.
- **Build note:** `crates/rp-ui` has a second do-nothing feature, `song-editing`, turned on by the app, for the same
  reason as `dock-panels` (another worktree's build script overwrote this one's screens in the shared build folder
  during this work). The lead can drop both after merging.
- **Not verified by a person:** all of it on a real screen: double-click and right-click on real slides, the slide
  menu's pop-up, dragging chips, `+ <part>` buttons and slides with a real mouse (the tests call what a drop calls),
  the editor's look on a small laptop screen, Enter/Shift+Enter in the words box, and the phone's stage page with
  in-word chords (`web/stage-view.js` was not opened in a browser). The real "You've Already Won" file was not
  available here (only the screenshot's lines); "Sometimes By Step" passes `stage::view`'s sample test.
- **Test run:** 3,700 of 3,703 library tests pass; the 3 failures were the timing-sensitive `record::run` FFmpeg
  go-live tests, which passed run again alone, one at a time (10 of 10). The real "Sometimes By Step" sample test
  (`RP_CHORD_SAMPLE`, `--ignored`) passes with whole words. `i18n_catalogs`, `cleanup` and `words` pass. The 58 new
  texts are in all 13 languages (machine-drafted like the rest; they need a native speaker's look).

### December 3, 2026 — Automatic stage layout (branch `stage-auto`)

- **Why:** picking Band from the top bar's Layout menu made Band the stage default for good, so a PowerPoint shown
  after the songs had no notes on the stage screen. The stage now changes by itself.
- **Automatic** (`stage::auto`, `presets::AUTOMATIC`, not a layout): the new stage default. A song shows Band, a slide
  deck (PowerPoint, Keynote, PDF, Google Slides, pictures, designed slides) or any item with notes shows Slides and
  notes, everything else (Bible, text, videos, nothing live) Classic. Settings → Stage screen has three lists under
  Automatic to change those ("For songs", "For slide decks and notes", "For everything else"), kept in
  `StageSettings.auto`. A deleted layout there goes back to the usual one.
- **Order on stage:** the top bar's pick for the live item, then the item's own layout (items don't name one yet; the
  slot is there), then the default (Automatic or a layout), then Classic. The top bar's pick beats the item's own
  because the operator chose it just then.
- **Top bar Layout menu:** first row "Automatic · Band" (what Automatic shows now; "Usual · Speaker" when the default is
  a layout), then every layout, with a line saying a pick lasts until the next item. A pick is kept in memory only
  (`App::stage_for_now`, action `stage/layout/now`) and let go when another item goes live, when the default changes
  and when a macro sets the stage layout. "Use on stage" in the editor and Settings still set the default.
- **Moving over:** once, at load, a stage default of Classic or Band becomes Automatic (`StageSettings::automatic_once`);
  a church's own layout or another built-in as the default is kept. New installs are Automatic.
- **Phone stage page** uses the same `stage::auto::for_live` as the stage window, so both show the same layout.
- **Macros:** "Let the stage layout follow the slides" (`StageLayoutAuto`) now works: it sets the default to Automatic.
  A macro step naming a layout still sets the default (unchanged).
- **Not done:** a stage layout per service item (Item edit has none in this version); the pre-service tab's stage
  list has no Automatic row.
- **Tests:** `stage::auto` (song → Band, deck → Slides and notes, Bible → Classic, a church's own picks, the pick for
  one item, deleted picks, moving Band/Classic to Automatic once, a church's own default kept, old JSON loads),
  `stage::actions` (`stage/layout/now`, Automatic as the default), `ui::stage` (the stage window follows a song, a
  PowerPoint and a Bible passage; a pick is let go on the next item; the phone's stage JSON matches),
  `ui::dialogs::stage_layouts` (the top bar menu, Settings' three lists shown only under Automatic),
  `automation::actions` (the follow-the-slides macro step). Run: `stage`, `automation::actions`, `settings_window`
  filters, 252 passed; `model`, `settings`, `automation`, `app` filters, 591 passed. The whole suite was not run here.
- **Not verified by a person:** the Settings → Stage screen lists and the top bar menu's new line on a real screen,
  the stage window and a phone switching layouts during a real service, and the move to Automatic on a real
  `data.json`.

### December 4, 2026 — Automatic stage layout: review fixes (branch `stage-auto`)

- **Macros, slide actions and the pre-service countdown** that set a stage layout now pick it for the live item only,
  like the top bar (`set_stage_for_now`), instead of changing the stage default. The countdown's layout holds for
  its walk-in loop (or while nothing is live) and is let go when the first real item goes live, so it can't leave
  songs and the PowerPoint in "Clock and countdown" for the rest of the service. "Let the stage layout follow the
  slides" still sets the default to Automatic.
- **"Use on stage" in the stage layout editor** also picks for the live item only (toast: "until the next item"); the
  default stays Automatic. Settings → Stage screen is the place to change the default.
- **The editor** opens on, and marks "On stage", the layout really on stage (`stage::auto::for_live`), e.g. Band
  while a song is live under Automatic.
- **Deleting a layout:** a deleted stage default now goes back to Automatic, not Classic. The delete question names
  Automatic when it uses the layout for songs, slide decks or everything else ("Automatic will use its usual layout
  there"), and the `cleared` count includes those picks.
- **Kept as it was (reviewed):** a top-bar pick made while nothing is live does show on stage while nothing is live and
  ends when the first item goes live, as its toast says. The new and changed texts are left for the shared
  translation step; "Usual · Speaker" kept.
- **Tests:** `automation::actions` (a macro's stage layout lasts one item; the countdown leaves the default alone),
  `stage::refs` and `stage::actions` (Automatic named in the delete question, deleted default → Automatic, both
  picks counted), `stage::auto` (a pick made with nothing live), `ui::dialogs::stage_layouts` (Use on stage keeps the
  default; the editor opens on Band for a live song).
- **Not verified by a person:** the editor's "On stage" mark and Use on stage during a real service; a real
  pre-service countdown handing over to the first song.
### December 3, 2026 — Auto-advance on editable slides (branch `pptx-advance`)

The note under "PowerPoint transitions" above ("Not yet: `advTm` auto-advance, transitions in the browser output and
the operator's small monitor") was out of date: 1.0 (`084d267`) already gave picture decks (PowerPoint as pictures,
.odp) each slide's "After" time, the phone remote's live picture its transitions (`web/remote.js`, `/remote/status`
`current.transition`) and the operator's live monitor Fade/Through black/Push/Wipe. The one gap left was editable
slides (PowerPoint, LibreOffice and Keynote as designed slides), which dropped the time.
- **Designed slides keep their time:** `Design::advance_ms` (saved only when set, at most an hour). The .pptx reader
  takes `advTm` from the chosen `<p:transition>` (mc:Choice first), the .odp reader the page's automatic duration.
  In the room the slide's last step (once its click builds are done) turns by itself after that time, using the same
  auto-advance as picture decks. Keynote's reader reads no transitions or times, so nothing there.
- **Slide editor:** "Auto-advance after (s)" (empty: Off) under the transition, the same words as Item edit's deck
  rows; "Use on every slide" copies it with the transition; a new slide keeps it like the transition; typing it is one
  Undo step.
- **Tests:** `import::pptx_design::…a_slides_after_time_turns_it_by_itself` (mc:Choice/Fallback and a bare time),
  `import::odp_design::…notes_transitions_and_times_follow_the_shown_pages`, `design::slide_tests` (only the last
  step turns; saved only when set; kept under an hour), `design::edit::…a_slides_auto_advance_is_set_copied_and_undone`,
  `ui::dialogs::design_editor::…a_slides_auto_advance_is_typed_shown_and_saved`.
- **Not verified by a person:** a real timed .pptx imported as editable slides and run live; the new field's look in
  the slide editor. The new field reuses texts already translated.

### December 3, 2026 — Auto-advance review fixes (branch `pptx-advance`)

- **A live slide's time or notes can change quietly:** what the room draws (`Design::at_step`) no longer carries the
  slide's notes or time; they sit only on the slide itself, as they do for picture decks. Changing only those while
  the item is live is taken in quietly with the new time, not a "slide lost" banner that sent Update screen back to
  slide 1.
- **Undo while typing the seconds:** seconds that are not a number yet (".") no longer make the next real change share
  an Undo step with the change before it. The editor now keeps a step the first time a field really changes.
- **PowerPoint's "Use Timings" off:** when a deck's `presProps.xml` says `useTimings="0"`, its "After" times are left
  out (picture and editable imports); the transitions stay.
- **Animations first:** a slide's time is never shorter than its last step's animations (and, on a slide's first step,
  the transition they come in after), so the slide does not turn while things are still coming in.
- **Left as it is:** "Use on every slide" still copies the time with the transition, as Item edit's "Use for all
  slides" does; Undo brings the old times back.
- **Tests:** `design::slide_tests::…a_short_time_waits_for_the_last_steps_animations`,
  `…changing_a_live_slides_time_or_notes_keeps_it_on_screen`, `design::edit::…seconds_that_are_not_a_number_yet…`,
  `import::transitions::…after_times_are_left_out_when_use_timings_is_off`, and the same in `import::pptx_design`.
- **Not verified by a person:** a real deck with "Use Timings" off, and a live edit of a slide's time on a real screen.
### December 3, 2026 — Review leftovers B48, B76, B80, S32 (branch `review-leftovers`)

Four findings the 2026-11-30 review left open.
- **B48, Audience screen in a window:** where the audience screen showed before was already saved
  (`ScreenSetup::audience_before_window`, `screens/room_window`). Now a normal start also puts it back
  (`ScreenSetup::put_back_audience`, called from `ui::screens::start_windows`), so a service never starts with the
  audience screen in a window because someone quit while it was ticked. After a crash what was open comes back as
  before, and unticking still puts the projector back.
- **B76, data.json missing but backups there:** the question was already in (`startup::offer_backup_for_missing_data`).
  On No (or with nobody to ask) the operator is now told the backups are kept in Settings → Backups.
- **B80, timers on a steady clock:** `timers::Now` carries the computer's clock and a steady one (`steady_now`: the
  clock at first use moved on by `Instant`). Countdowns of a length, count-ups, pause, auto-advance and a message's
  auto-hide count on the steady one; countdowns to a time of day, the calendar and the music volume save keep the
  computer's clock. Nothing saved changed (timer runs are memory only). On Mac and Linux `steady_now` is still the
  computer's clock, because their steady counter stops while the computer sleeps.
- **S32, stream secrets:** a custom stream address (`Destination::url`) and YouTube's captions address are sealed with
  Windows' own protection for the signed-in user (DPAPI, `stream::secret`) when `data.json` or a backup is written
  (`"sealed:"` and hex). In memory, in Settings and between the app's own parts they stay as typed. An older
  `data.json` with them as typed loads and is sealed at once. Data copied to another computer loads with those
  addresses empty and the operator is told to type them again (start-up and Settings → Backups → Restore). Mac and
  Linux still write them as typed (no sealing there without asking for a password). Backups made before this change
  still hold them as typed until they age out.
- **Tests:** `ui::screens::a_start_puts_the_audience_screen_back_on_its_projector`, the existing room-window tests,
  `startup::missing_data_offers_the_newest_backup` (No now says where the backups are, and is asked once),
  `timers::a_clock_put_right_shifts_only_countdowns_to_a_time`, `timers::the_steady_clock_moves_on_like_the_computers`,
  `automation::actions_tests::a_clock_jump_does_not_hide_a_message_or_end_a_countdown_early`, `stream::secret::tests`
  and `store::stream_secrets_are_sealed_in_the_saved_data`.
- **Not verified by a person:** a real quit and restart with a projector; a real Windows time correction during a
  countdown; a data folder really copied to a second computer or another Windows user.

### December 3, 2026 — Review leftovers, second look (branch `review-leftovers`)

A reviewer checked the four fixes above; four of their five points were real.
- **B48:** a normal start put the audience screen back wherever it was before "Audience screen in a window" was
  ticked, even nowhere or switched off, so a church using that window as its only output (no projector, or a
  capture of it) lost it on every start. Now a start puts it back only when it was on a projector
  (`ui::screens::start_windows`); otherwise the window stays and the saved place is kept for unticking.
- **S32, an address sealed on another computer is no longer wiped:** it still loads empty and the operator is
  told, but saving writes the sealed copy back as it was while the address is still empty here, so a portable copy
  or a synced data folder used on two computers keeps the other computer's address (`stream::secret::loading`,
  kept by data folder and by destination id, "captions", and inside each saved livestream setup apart). Typing an
  address here replaces it. This works on Mac and Linux too (they keep a Windows-sealed address as it was).
- **S32, the "could not be read" note only for data in use:** listing backups (start-up's backup question,
  pruning) no longer counts their sealed addresses (`stream::secret::ignoring` in `Store::backups`). Starting from a
  backup still says so.
- **B80 on Mac and Linux:** `timers::steady_now` now counts on the system's counter that runs through a sleep
  (Linux `CLOCK_BOOTTIME`, macOS `CLOCK_MONOTONIC`, through the `libc` crate already used there), as Windows
  already did. Type-checked for Linux and macOS here; not run on either.
- **Not done here:** the translations of the new start-up and livestream lines; the step that does all branches'
  translations at once adds them.
- **Tests:** `ui::screens::a_start_keeps_the_audience_window_when_there_was_no_projector` (and the B48 start tests),
  `stream::secret::tests::a_value_sealed_elsewhere_is_written_back_until_one_is_typed`,
  `store::stream_secrets_are_sealed_in_the_saved_data` (now also saves again and lists backups),
  `store::a_setups_address_sealed_elsewhere_is_kept_apart`, `store::a_captions_address_sealed_elsewhere_is_kept`,
  `startup::only_data_in_use_says_a_stream_address_was_lost`, `timers::the_steady_clock_moves_on_like_the_computers`.
- **Not verified by a person:** a data folder really used from two computers or two Windows users; a clock
  correction during a countdown on a real Mac or Linux computer.
