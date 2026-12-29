# GitSpark Plans

Working list of open follow-ups agreed with the user. Implemented and fixed
items are recorded in `CHANGELOG.md` and removed from this list.

## Goals

The through-line for every item on this list is:

- **Faster** — more responsive UI, no work that blocks the frame thread.
- **Leaner** — lower memory consumption.
- **Better UX** — closer to the GitHub Desktop workflow and visual language.

When several solutions are possible, prefer the one that advances these three
goals. GitHub Desktop is the reference for behaviour and visual language, not
something to copy blindly: port the intent, not the implementation.

## Priority order

Reviewed 2026-12-29. This is the working order for the open items, based on
user impact, risk and dependencies; item numbers refer to the sections below.
It is not a release commitment: a confirmed crash or data-loss bug always
goes to P0. Revisit the order after each release.

### P0 — do first

1. **2.1 — Windows snap/taskbar check.** Verify the frameless window quickly.
   If snap or taskbar behaviour is broken, fix it before further
   window-chrome polish.

### P1 — core UX and accessibility

2. **10.3, phase 1 — keyboard audit and shared focus primitives.** Start the
   audit in parallel with P0 and build the shared focus-ring, roving-focus,
   overlay and dialog-focus pieces. Use them in 2.2, 3, 7, 8, 10.2, 10.4 and
   11 as those items are touched; full app coverage then proceeds
   incrementally rather than as a retrofit at the end.
3. **8 — Switch Branch dialog.** Fix the joined radio group, the
   Windows/Linux primary-button order and the keyboard/focus behaviour.
4. **3 — Configure commit options.** Restore the commit-form gear with a
   GitHub Desktop-style options popover and keyboard support.
5. **10.4 — Split-diff selection.** Move selection controls to the centre
   gutter for both columns and support selecting a whole block of changes.
6. **10.2 — Line/block discard actions.** Implement only after the selection
   model in 10.4 is settled; this needs an explicit discussion and thorough
   tests for partial-hunk and mixed-block cases.
7. **7 — Publish branch split button and dropdown geometry.** Match GitHub
   Desktop's split-button shape and align the Fetch origin dropdown with its
   button.
8. **11 — Copy file path and Copy relative path.** The file context-menu copy
   actions do not put anything on the clipboard; small, user-visible
   correctness bug.
9. **10.1 — Committer avatar.** Small, low-risk parity improvement; ship it
   together with one of the commit/diff PRs if convenient.

### P2 — after the core flows are stable

- **9 — Measurement.** Continue the performance baseline and close the open
  gaps; use the results to choose any further speed or memory work.
- **1 — Theme visual comparison.** Compare both families and all appearance
  values with GitHub Desktop and fix the remaining surface differences.
- **13 — Diff selection, history display and appearance follow-ups.** Text
  selection in diffs, Unified/Split for History commit diffs, font settings in
  Appearance, the copy-SHA tooltip and the diff change-status icon.
- **14 — Repository result caching.** Make the UI show the previous result
  during background synchronization and make empty-repository/no-diff states
  while changes exist as rare as possible. Audit GitHub Desktop's caching,
  refresh scheduling and invalidation first; measure with 9.
- **12 — Changes tab count badge.** Fix the count bubble background in the
  GitHub Desktop light theme.
- **2.2 — Menu-bar follow-ups.** Decide the remaining menu items and whether
  Linux gets client-side window controls.
- **15 — Force push Recommended state.** Wire the GitHub Desktop
  `Recommended` state when amend/rebase/squash/reorder support lands.

### P3 — visual polish

- **4, 5, 6 — Network and chrome polish.** Fetch progress bar, smooth stop of
  the Fetch rotation, and dimming the menu bar when the window is inactive.

## Workflow

- `master` is the stable line of the fork `yunatel/GitSpark` (`origin`). **Do
  not push directly to it.**
- Start every change from an up-to-date `origin/master` in its own branch. If
  the task is listed here, name the branch for that plan item; otherwise use a
  descriptive branch name (`feat/...`, `fix/...`, `docs/...`).
- Implement the change with the necessary tests and verification.
- Before opening a PR, remove the completed item(s) from this plan (if any)
  and record what was done in `CHANGELOG.md`, in the same branch.
- Open the PR only after that, against `master` in `yunatel/GitSpark`. Merge
  PRs only manually by the repository owner; agents never merge them.
- Do not use the `upstream` remote (`JacobSamro/GitSpark`); work only in the
  fork. Delete the branch after its PR is merged.

## 1. Theme visual comparison

**Status:** Open

The GitHub Desktop theme family and its tokens are implemented; see
`CHANGELOG.md`. Remaining work: compare both theme families and all three
appearance values (Light, Dark, System) side by side with the installed GitHub
Desktop, especially the toolbar/title-bar composition in the light theme.
Fix the remaining surface differences and verify both families in the native
app.

## 2. Menu-bar and window-chrome follow-ups

**Status:** Open

The GitHub Desktop-style menu strip (`File`, `Edit`, `View`, `Repository`,
`Branch`, `Help`) is implemented; see `CHANGELOG.md`. Remaining work:

### 2.1 Windows snap/taskbar check

**Status:** Open

Verify snap and taskbar behaviour of the frameless window. If it is broken,
fix it before further window-chrome polish.

### 2.2 Menu layout and Linux window controls

**Status:** Open

- Decide how much of GitHub Desktop's menu layout to mirror item by item
  (for example `Find` in Edit, `Worktrees` in View).
- Decide whether Linux should also use client-side window controls (currently
  it keeps the window manager's frame and only adds the menu row).
- Keyboard navigation of the top-level menu bar (Alt/arrows, Home/End,
  Enter/Space, Escape; focus returns to the invoking control) is part of
  10.3.

## 3. Configure commit options (the gear in the commit form)

**Status:** Open

GitHub Desktop's gear button in the commit form opens a commit-options
popover; GitSpark's gear used to open Global Settings instead, which is the
wrong action. Settings now live in `File ▸ Options`; the gear is temporarily
omitted. Next: port GitHub Desktop's "Configure commit options" popover and
put the gear back there.

The popover must also be fully keyboard-operable: the gear is reachable by
Tab, Enter/Space/ArrowDown opens the popover, focus moves into it, its options
are navigable with the arrow keys, Escape closes it and focus returns to the
gear. See 10.3.

## 4. Progress bar on the Fetch origin button

**Status:** Open

While a fetch (and the other network actions) is running, GitHub Desktop shows
a progress bar across the background of the Fetch origin button. GitSpark
already has an indeterminate sweep for push/pull, but it is not drawn for
Fetch, and the visual does not match GitHub Desktop's button background bar.
Make the progress treatment consistent for Fetch, Pull, Push, Publish branch
and Publish repository, using GitHub Desktop's appearance as the reference.

## 5. Smoothly stop the Fetch rotation animation

**Status:** Open

The Fetch icon currently spins with a repeating animation and snaps back to
its original orientation when the request finishes. GitHub Desktop lets the
rotation decelerate into the starting position. Animate the final rotation
back to 0° (or otherwise ease it out) instead of abruptly removing the
animation, and make sure the same treatment applies when switching between
Fetch/Pull/Push states.

## 6. Dim menu-bar text when the window is inactive

**Status:** Open

In GitHub Desktop, the `File`, `Edit`, `View`, `Repository`, `Branch` and
`Help` labels dim when the window loses focus. GitSpark's custom menu strip
currently keeps the active-window colours. Track window activation and apply
the inactive/muted menu-bar text colour (including hover/open states) to match
GitHub Desktop.

## 7. Publish branch split button and dropdown geometry

**Status:** Open

The Publish branch control should match GitHub Desktop's split-button shape:
the main part labelled `Publish branch` and a narrow chevron button on its
right for opening the dropdown. The `Fetch origin` dropdown should align with
the button and match its width (the button's side), rather than using the
current fixed network-dropdown width. Reuse the existing network dropdown
behaviour and verify the split button in both the unpublished and published
states.

Both halves must be reachable and operable from the keyboard. Opening the
dropdown moves focus into it, arrow keys/Enter choose an item, Escape closes
it and returns focus to the button. The overlay and focus behaviour is part
of 10.3.

## 8. Switch Branch dialog should match GitHub Desktop styling and button order

**Status:** Open

In GitHub Desktop the two choices in the Switch Branch dialog ("Leave my
changes…" / "Bring my changes…") sit flush in one shared bordered group, with
a single divider between them. In GitSpark each option is its own rounded card
with a 6px gap, which looks looser than the reference.

Make the options a single "слипшийся" group: one outer border, no per-row
gap, rows touching and separated only by a divider, with the selected row still
marked by its accent border/highlight. Check both the dark and light themes in
the native app against GitHub Desktop.

Also swap the dialog's footer buttons on Windows/Linux to match GitHub Desktop:
the primary `Switch Branch` button goes on the left and `Cancel` on the right
(currently GitSpark renders `Cancel` first, then the primary action). On macOS
GitHub Desktop keeps `Cancel` first, then the primary button.

Relevant code: `render_stash_and_switch_dialog` in
`src/ui/app/change_dialogs.rs` (the `.gap(theme::z(6.0))`, the two
`render_branch_switch_option` children, and the footer `h_flex` that renders
`stash-cancel` before `stash-switch`) and `render_branch_switch_option` in
`src/ui/app/helpers.rs` (per-row `rounded`, `border_1`, background and hover).

GitHub Desktop reference (`development`):

- The two options are one `VerticalSegmentedControl` — a `fieldset` with a
  single radio group — not two independent cards. "Joined" is CSS: each item
  has one border with `border-bottom: 0`, and only `:last-child` gets its
  bottom border; top radii only on `:first-child`, bottom radii only on
  `:last-child`. See
  [vertical-segmented-control.scss](https://github.com/desktop/desktop/blob/development/app/styles/ui/_vertical-segmented-control.scss#L19-L34)
  and the markup in
  [stash-and-switch-branch-dialog.tsx](https://github.com/desktop/desktop/blob/development/app/src/ui/stash-changes/stash-and-switch-branch-dialog.tsx#L98-L124).
- Each item is title (semibold, ellipsis) + description (secondary colour);
  the radio is top-aligned with the title. Hover/focus only changes the
  background; there is no separate selected-row accent border in GD.
- Width is 450px in
  [_stash-changes.scss](https://github.com/desktop/desktop/blob/development/app/styles/ui/dialogs/_stash-changes.scss#L3-L5).
  GD's dialog has no "Files affected" list at all — that list is a GitSpark
  addition, so decide explicitly whether to keep it.
- When **Leave** is selected and the branch already has an associated stash,
  GD first asks whether to overwrite it
  ([L82-L96](https://github.com/desktop/desktop/blob/development/app/src/ui/stash-changes/stash-and-switch-branch-dialog.tsx#L82-L96)).
- Footer order is platform-specific: primary (OK) first on Windows/Linux,
  Cancel first on macOS
  ([ok-cancel-button-group.tsx](https://github.com/desktop/desktop/blob/development/app/src/ui/dialog/ok-cancel-button-group.tsx#L175-L192)).
  So swap the order on Windows/Linux but keep Cancel first on macOS.
- While stashing, GD shows a loading state and disables the dialog, closing it
  in `finally`
  ([L57-L79](https://github.com/desktop/desktop/blob/development/app/src/ui/stash-changes/stash-and-switch-branch-dialog.tsx#L57-L79)).
  Double-clicking an option submits the dialog.
- Title is "Switch branch" on non-macOS and "Switch Branch" on macOS.

Keyboard and focus behaviour is part of the same pass: give the radio group a
single tab stop with arrow-key movement, keep Tab focus inside the modal,
Escape cancels, focus returns to the control that opened the dialog, and
keyboard activation of both options and footer buttons matches the mouse
path. See 10.3.

## 9. Measure GitSpark against GitHub Desktop

**Status:** In progress

Set up repeatable measurements for the three goals (faster, leaner, better UX)
and compare them with the installed GitHub Desktop on the same machine.

Added under `perf/`:
- `measure-gitspark.mjs` — launches a fresh, isolated release instance with the
  automation channel and records: spawn → automation ready, first render, first
  ping, open repository, working-set/private memory idle/after open/after
  actions, snapshot cost, `select_tab` / `select_change` command RTT,
  `refresh_repo` completion, and (with `GITSPARK_TRACE_GIT=1`) git call count /
  MAIN-thread time. Results go to `perf/results/` (git-ignored).
- `measure-desktop.ps1` — samples GitHub Desktop's process totals and parses
  its recent production-log git timings.
- `process-metrics.ps1` — sums memory/CPU across processes (`-Name
  GitHubDesktop` for Electron, `-ProcessId` for a spawned GitSpark).
- `README.md` — protocol, caveats and what each metric means.
- `BASELINE.md` — the first curated baseline (2026-12-25, this machine).

First baseline (2026-12-25, GitSpark repo, release build, 3 runs):
- startup → automation ready 257 ms, first render 270.6 ms, open repo 2414.9 ms;
- memory after open 92.6 MB private / 50.2 MB working set (one process);
- traced run: 75 git calls, **0 on MAIN**, 3.7 s total;
- GitHub Desktop fresh profile with one repo (5 processes): 455.9 MB working
  set / 341.1 MB private after ~10 s; window visible ~856 ms (single run);
- old long-lived GD instance: 579.8 / 553.9 MB — memory grows with uptime;
- default snapshot automation: 557–658 ms per command; with `lean: true`:
  34–35 ms including the 32 ms poll, so UI-thread handling is a few ms.

Done:
- opt-in `GITSPARK_TRACE_STARTUP=1` logs the first render of the app view;
- `select_tab` / `select_change` accept `lean: true` (skip snapshot) for
  latency measurements;
- a controlled GD run was taken by swapping its app-data profile (old profile
  restored afterwards); `--user-data-dir` does not isolate it.

Open gaps:
- a real frame metric: first render is still not "first frame presented";
  frame intervals / input-to-photon are not measured;
- the GD profile swap is manual and destructive until restored; a guarded script
  would make it repeatable;
- add a `ping` baseline so the 32 ms poll can be subtracted from lean timings;
- measure a small and a large repository, not only the GitSpark repo;
- GitHub Desktop's production logs only contain git operations over 1 s and
  occasional `[Timing]` action lines, so they are a qualitative cross-check,
  not a latency distribution.

## 10. GitHub Desktop-style commit, diff and keyboard interactions

**Status:** Open

Follow-ups for the commit-message and diff surfaces, plus app-wide keyboard
navigation. Use GitHub Desktop as the behavioural and visual reference where
it is sound, and platform accessibility conventions as the baseline.

### 10.1 Show the committer's avatar in the commit message block

Add the avatar of the person making the commit to the commit message block,
as GitHub Desktop does. The avatar must correspond to the committer (not a
generic placeholder or the repository owner) and update when the active
committer or repository changes. Check the layout in both themes and keep a
stable automation ID for the avatar.

### 10.2 Line- and block-level discard actions in the diff

**Status:** Open — discuss the interaction before implementing.

Allow selecting a specific line or a block of changed lines in the diff and
invoke Discard actions from its right-click context menu, as in GitHub
Desktop. Offer `Discard added line`, `Discard added lines`,
`Discard modified line`, and `Discard modified lines` as appropriate for the
selection: an added line, a modified line, a block of additions, a block of
modifications, or a mixed block containing both deletions and additions.
Define selection semantics, the exact menu labels for each case, how partial
hunks are applied to the index/working tree without touching unselected
changes, confirmation/undo behaviour, and keyboard access to the same
actions. Keyboard activation of these actions is part of 10.3.

### 10.3 Keyboard navigation and visible focus across the whole app

**Status:** Open — audit and interaction design before implementation.

Make every part of GitSpark operable without a mouse, not only the diff.
Agree on one keyboard and focus model first, then implement it through shared
primitives instead of per-screen handlers. Use platform desktop conventions
and established accessibility guidance as the acceptance bar: every
interactive control is reachable and operable, focus is always visible and
predictable, and there are no keyboard traps.

Audit first:
- Inventory every interactive surface: title and menu bar, repository tabs,
  toolbar, sidebar tabs and filter, changes/history lists, commit form and
  gear options, diff and its centre gutter/selection controls, dialogs,
  dropdowns/popovers/context menus, resizable splitters, status bar and
  update controls, window controls, settings, and the add/clone/create-repo
  flows.
- Run a keyboard-only pass through every core flow on each supported OS and
  record missing tab stops, invisible or obscured focus, traps, mouse-only
  hover actions, and overlays that do not restore focus.

Required behaviour:
- Tab order follows visual and reading order within each pane. Composite
  controls use roving focus so Tab does not step through every row; disabled
  controls are skipped. Tab/Shift+Tab cannot leave a modal dialog.
- Every focused control has a clearly visible focus indicator built from
  theme tokens, with sufficient contrast, and in both theme families and
  light/dark appearance it must remain visible against hover, active and
  selected states. It must not be clipped by a scroll container or covered by
  an overlay/splitter. The focused item scrolls into view.
- Focus survives re-renders, async updates, virtualization and tab/repo
  switches. If the focused element disappears, focus moves to a predictable
  logical neighbour instead of being lost.
- Standard keys work as expected: Enter/Space activate buttons, checkboxes,
  switches and toggles; arrows and Home/End move within menus, tabs, radio
  groups and lists; PageUp/PageDown scroll lists; Escape dismisses the
  topmost overlay. Shortcuts use platform modifiers (Ctrl on Windows/Linux,
  Cmd on macOS) and are discoverable in menus.
- Opening a menu, popover, dropdown or context menu moves focus into it;
  arrows/Home/End navigate, Enter activates, Escape closes and focus returns
  to the invoking control. Nested overlays close topmost first. The context
  menu can be opened from the focused element with the platform's
  context-menu gesture (Menu key or Shift+F10 where applicable) and anchors
  to that element; it exposes the same actions as right-click.
- Dialogs put initial focus on the first meaningful control, keep background
  content out of the tab order, and return focus to the trigger on
  close/cancel/Escape. Errors and status changes are focusable or announced
  so keyboard and screen-reader users notice them; background success or
  failure never drops focus.
- The custom menu bar is usable from the keyboard (Alt/F10 where standard,
  then arrows, Home/End, Enter/Space and Escape). Repository tabs, toolbar,
  sidebar, commit form, diff and status bar are reachable in a predictable
  order, with a documented shortcut (for example F6) to move between major
  regions. Resizable splitters are focusable and adjustable from the
  keyboard.
- Text inputs retain native editing, navigation, selection, copy/paste and
  IME behaviour. App shortcuts do not fire while typing or composing.
- Returning to the window, switching tabs/repositories, or dismissing an
  overlay restores focus to the last relevant control; timers and background
  updates never steal focus.
- Expose role, name, state/value and focus/selection through native
  accessibility APIs (UI Automation on Windows, the macOS accessibility
  APIs, AT-SPI on Linux) so keyboard focus and assistive technology agree.

Diff-specific requirements:
- Diff content is one region of this model. It has a visible focus indicator
  on the focused line or block, distinct from change selection; arrows,
  PageUp/PageDown, Home/End and Ctrl+Home/End move focus and keep it scrolled
  into view. Space/Enter toggles the focused change in line with 10.4, and
  the context-menu gesture opens the discard actions for the focused line or
  block in line with 10.2.
- After a discard or any diff refresh, focus lands on the nearest remaining
  line/block with a consistent selection instead of disappearing. The centre
  selection controls in split view are reachable and operable from the
  keyboard and never become mouse-only.

Implementation and verification:
- Extract/reuse shared focus-ring, roving-focus/list, menu/overlay and
  dialog-focus primitives following the design-system and composition rules
  in AGENTS.md; do not add per-screen keyboard hacks to `app.rs`. Keep stable
  IDs and expose focus state to the automation snapshot.
- Acceptance is a keyboard-only walkthrough of all core flows on each
  supported OS and both theme families, with no unreachable control,
  invisible/clipped/obscured focus, trap, lost focus after a state change,
  or mouse-only action. Spot-check the same flows with a native screen
  reader and document intentional shortcuts.

### 10.4 Split diff: selection controls and block selection at the centre

**Status:** Open — discuss the interaction before implementing.

Match GitHub Desktop's split diff layout. GitSpark currently shows selection
checkboxes for changes on the left and in the middle; GitHub Desktop shows a
single selection control only in the centre gutter for both columns, so the
control for left-hand changes appears on their right, at the middle. Move the
selection controls accordingly and make the centre area usable to select a
whole block of changes, not just individual lines. Preserve the existing
discard context-menu wiring and check alignment in both themes.

The centre controls must also be reachable and operable from the keyboard,
with visible focus and block selection, as part of 10.3.

## 11. "Copy file path" and "Copy relative path" do not work in context menus

**Status:** Open

The file context menu items for copying a path do not put anything on the
clipboard. Both `Copy file path` and `Copy relative path`/`Copy relative file
path` (the exact label depends on the platform) are affected. Fix them in the
Changes and commit-file context menus (`src/ui/changes_context_menu.rs`,
`src/ui/commit_file_context_menu.rs`), make sure the copied absolute path is
the full filesystem path and the relative path is relative to the repository
root with the platform's separators, and cover both actions with automation
or unit tests that read the clipboard back. Check the labels in
`src/ui/labels.rs` and keep the existing automation actions in sync.

## 12. Changes tab count badge has the wrong background in GitHub Desktop light theme

**Status:** Open

In GitHub Desktop's light theme the Changes tab count bubble uses
`--tab-bar-count-background-color: $gray-200` (#e1e4e8) with the normal text
color. GitSpark's Changes tab currently reuses `theme::toolbar_badge_bg()`,
whose GitHub Desktop light arm is #586069 — the toolbar ahead/behind badge
color, not the tab counter color — so the count bubble is too dark against the
light tab bar.

Add a dedicated tab-counter background token matching GitHub Desktop's light
(#e1e4e8) and dark (#444d56) values and use it for the Changes count bubble in
`render_interactive_tab_bar`. Keep `toolbar_badge_bg()` for the toolbar network
badges and tags. Check the tab headers in both themes and the light/dark arms,
including zero and 300+ counts.

## 13. Diff text selection, history display and appearance follow-ups

**Status:** Open

Follow-ups from a review of the diff and history surfaces against GitHub
Desktop. They complement 10.2 and 10.4: those deal with choosing changes via
checkboxes/centre-gutter controls for include/discard, while 13.1 is ordinary
text selection and copying of the displayed diff.

### 13.1 Select and copy displayed text in diffs (Changes and History, Unified and Split)

Allow selecting the text rendered in diffs with the mouse (click-drag,
double-click a word, and the usual platform selection gestures) in file diffs
in both **Changes** and **History**, and in both **Unified** and **Split**
display. Selected text gets the theme's selection highlight, and the selection
is cleared when the file, commit or view mode changes.

Copying the selection with the platform shortcut (Ctrl+C / Cmd+C) puts the
selected diff text on the clipboard. Decide explicitly whether line numbers and
diff prefix characters (`+`/`-`/space) are included; default to copying only
the code/content text. Text selection must not trigger the line-inclusion
checkboxes or the discard/menu gestures from 10.2 and 10.4, and drag-select
must not be mistaken for a block/line selection. Works in read-only History
diffs as well as working-tree Changes.

### 13.2 Configure Unified/Split for History commit diffs

When viewing a commit's changed files in **History**, add the same Unified /
Split display choice that GitHub Desktop offers in its diff options (gear)
menu, so History commit diffs are not stuck in one mode. Reuse the shared
diff-display preference and the Changes diff-options control; the chosen mode
applies immediately, persists across restarts and is shared (or documented as
separate) between Changes and History. Expose stable automation IDs and verify
both modes in both themes.

### 13.3 Change-status icon in the diff header after the settings button

Add GitHub Desktop's file change-status icon to the diff header, placed after
the diff settings/gear button, as in GitHub Desktop's `DiffHeader`. The glyph
and colour must reflect the file's change type (added, modified, deleted,
renamed, copied, conflicted, etc.), with a tooltip naming the status, in both
Changes and History and in both display modes. Keep a stable automation ID.

### 13.4 "Copy the full SHA" tooltip on copy buttons

Add the GitHub Desktop tooltip **"Copy the full SHA"** to the copy button
(currently seen on commits in History), and to every other copy-full-SHA
control in the app. The tooltip appears on hover and on keyboard focus, the
button has an accessible name, and activating it still copies the full commit
SHA to the clipboard. Verify the tooltip placement and keyboard path in both
themes.

### 13.5 Font settings in Appearance

Add font configuration to **File ▸ Options ▸ Appearance**: choose the UI font
family and base font size, with an optional separate monospace font for diffs
if that is useful. Persist the choices in `AppSettings`, apply them across the
app (including diff content), keep `system-ui` at 12px as the default per
`design.md`, and provide a way to reset to defaults. Expose stable automation
IDs and verify the settings in both theme families and light/dark appearance.

## 14. Cache repository-derived results like GitHub Desktop

**Status:** In progress — GitHub Desktop audit recorded; first caching/sync
slice implemented, remaining invalidation/tests/measurements listed in 14.3–14.4.

**Primary goal:** make situations where GitSpark displays an empty repository
or shows no changes/diff files while changes actually exist as rare as
possible. The UI must not present "no changes" (or an empty diff list) merely
because the git result has not arrived yet; it should show the last known
result immediately and reconcile it with fresh data in the background. While
that background synchronization is in progress, keep the previous result on
screen and show a subtle synchronization indicator — in the status bar and in
the command block, following GitHub Desktop's refreshing/background-progress
presentation — instead of replacing the content with a spinner or an empty
state.

The secondary goal is for switching repositories, tabs, commits and filter
states to feel instant: repository-derived results such as diff counts,
changed-file stats and similar aggregates should not make the UI wait on git
every time the view appears. Compare GitHub Desktop's approach with GitSpark's
current one, then implement the caching layer that delivers both goals without
showing stale data.

### 14.1 Audit GitHub Desktop

Inspect the GitHub Desktop source (development branch) to answer:
- Which repository-scoped results are cached or retained in memory (working
  directory status, changed files and their diff stats/counts, history/commit
  data, ahead/behind, branch and remote state, etc.), where they live (stores,
  models, data-store helpers) and how long they survive.
- Is the cache per repository, per tab/worktree, per window or global? Is
  anything persisted across restarts, and if so how is its validity checked?
- How are values refreshed — on repository selection, tab/view switch,
  window focus, filesystem watcher events, git operation completion, timers
  or a periodic schedule, or manual refresh? Note any debouncing, coalescing,
  cancellation and stale-while-revalidate behaviour.
- What invalidates or evicts entries: repository/working-tree mutations,
  branch/HEAD/worktree changes, config changes, background fetch/pull,
  external edits, repository removal, memory pressure/LRU limits?
- How does GitHub Desktop compute diff counts/stats efficiently in the first
  place (e.g. one combined git invocation or incremental updates), and what
  does it deliberately not cache?

Record the findings here before choosing the design, with file references to
the GitHub Desktop implementation.

**Audit findings (desktop/desktop `development` @ `6078524`, 28 Dec 2026):**

*Scope and lifetime.* GitHub Desktop does not persist the git-derived
repository results reviewed below. All of them live in renderer-process memory
for the lifetime of the app.
Three app-singleton containers in `AppStore` hold it, keyed by
`getRepositoryStateKey` (`id:path`, or `hash:` for unsaved repositories — see
`app/src/models/repository.ts:114`), so each worktree gets its own entry:

- `RepositoryStateCache` (`app/src/lib/stores/repository-state-cache.ts:33-85`)
  keeps the whole `IRepositoryState` per repository/worktree: working-directory
  status with files (and per-file partial-selection masks), the selected
  files/diff, `commitSelection` (selected SHAs, `changesetData` with
  `linesAdded`/`linesDeleted`, selected file, diff), branches (`tip`,
  `allBranches`, `recentBranches`, default branch, open PRs, force-push map),
  compare state (`commitSHAs`, form state), worktrees, `commitLookup`
  (`Map<sha, Commit>`), `localCommitSHAs`, `aheadBehind`, `remote`,
  `lastFetched`, author, tags, conflict state and commit message/co-author
  inputs.
- `GitStoreCache` (`app/src/lib/stores/git-store-cache.ts:20-124`) keeps one
  `GitStore` per working directory. `GitStore` holds history SHAs, commits,
  branches/tags/remotes, stash entries and `aheadBehind`
  (`app/src/lib/stores/git-store.ts:117-167`).
- `localRepositoryStateLookup` (`app/src/lib/stores/app-store.ts:677`) keeps a
  `changedFilesCount` + `aheadBehind` pair for every repository in the sidebar.

Entries are not keyed per branch, commit or view. There is no TTL, no LRU and no
memory bound: `RepositoryStateCache` has no delete method at all, and
`GitStoreCache.remove` is only called when the selected repository is found to
be missing (`app/src/lib/stores/app-store.ts:2408-2414`) or on repository
transfer/rename. `commitLookup` is never evicted. Linked worktrees are separate
entries (different working directory); when switching worktrees,
`RepositoryStateCache.seedFromWorktree` copies repository-shared data
(branch lists, default branch, open PRs, worktrees, `commitLookup`, remote,
`lastFetched`, author, tags) so the target can render immediately, but leaves
the working directory, checked-out branch, diff and in-flight state empty
(`app/src/lib/stores/repository-state-cache.ts:294-334`,
`app/src/lib/stores/app-store.ts:7400-7460`). Nothing derived is validated
against disk on reuse; `lastFetched` is reconstructed from the `FETCH_HEAD`
mtime (`app/src/lib/stores/git-store.ts:1600-1627`), and persisted data is
limited to user inputs/preferences (commit drafts, tags-to-push).

*What is computed and what is cached.* The working-directory list comes from
one `git status --no-optional-locks --untracked-files=all --branch
--porcelain=2 -z` invocation, whose header already carries the branch, tip,
upstream and ahead/behind — no separate ahead/behind call is made for it
(`app/src/lib/git/status.ts:190-288`, parsed at
`app/src/lib/stores/git-store.ts:1233-1285`). That status has no line counts:
GitHub Desktop deliberately shows only file status for uncommitted changes and
computes no per-file or total working-directory `linesAdded`/`linesDeleted`.

The line stats do exist for history/PR changesets. On commit selection,
`_loadChangedFilesForCurrentSelection` runs one
`git log <sha> -C -M -m -1 --no-show-signature --first-parent --raw
--format=format: --numstat -z` (or one `git diff --raw --numstat` for a range
or merge-base comparison) and stores files + `linesAdded`/`linesDeleted` in
`commitSelection.changesetData`
(`app/src/lib/stores/app-store.ts:2206-2269`,
`app/src/lib/git/log.ts:214-341`, `app/src/lib/git/diff.ts:250-339`). That is
only the currently displayed selection: it is replaced when the selection
changes, and the code comments that it "might wanna store the changed files per
SHA/path" — i.e. there is no per-commit/per-path cache. PR comparison
recomputes its own changeset the same way
(`app/src/lib/stores/app-store.ts:12285-12364`).

The diff text is computed on demand for the single selected file
(`getWorkingDirectoryDiff` / `getCommitDiff`); it is kept in state only while
that same selection stays selected, and a status refresh preserves the cached
diff when the selected file ID is unchanged
(`app/src/lib/stores/updates/changes-state.ts:63-104`). Switching files or
commits loads the diff again.

*Refresh triggers.*

- Repository selection: `_selectRepository` updates `selectedRepository` and
  emits before awaiting anything; `_selectRepositoryRefreshTasks` launches
  `_refreshRepository` without awaiting it
  (`app/src/lib/stores/app-store.ts:2356-2428, 2461-2498`), so the cached state
  of the newly selected repository is shown while the refresh runs.
  `refreshRepositoryCore` reloads status, remotes, branches, the active
  section, stash entries, author, worktrees, tags and compare state
  (`app/src/lib/stores/app-store.ts:4451-4548`).
- Window focus: the main process `focus` IPC calls
  `dispatcher.refreshRepository(selectedRepository)`
  (`app/src/ui/index.tsx:366-381`).
- View switch: changing to Changes updates the tab and emits first, then runs
  `refreshChangesSection` with `includingStatus: true`, i.e. `git status` is
  re-run on every switch (`app/src/lib/stores/app-store.ts:3639-3682,
  4756-4776`). Switching to History runs `loadLocalCommits` (a fresh commit
  query), but `_initializeCompare` skips rebuilding the history list when the
  tip is unchanged and commit SHAs are already present
  (`app/src/lib/stores/app-store.ts:4783-4796, 1991-2008`). Loaded commit
  objects are reused from `commitLookup`.
- Git operation completion: commit, checkout, discard, merge, fetch and the
  other mutation actions call `_refreshRepository` / `_loadStatus` afterwards
  (many call sites in `app/src/lib/stores/app-store.ts`).
- Filesystem watchers: none for repositories. Only the log `tailer.ts` watches
  a file; there is no `fs.watch`/chokidar on the working tree. External edits
  are picked up by the next status refresh: focus, tab switch,
  selection or a periodic pass.
- Timers: `RepositoryIndicatorUpdater` refreshes sidebar indicators for all
  repositories except the selected one sequentially every 15 minutes
  (+0–30 s skew) and may background-fetch for them
  (`app/src/lib/stores/helpers/repository-indicator-updater.ts:4-6, 43-124`,
  `app/src/lib/stores/app-store.ts:4597-4704`). For the selected repository,
  `BackgroundFetcher` uses the server-provided interval or defaults to 1 hour,
  minimum 5 minutes, and refreshes ahead/behind after a fetch
  (`app/src/lib/stores/helpers/background-fetcher.ts:8-18, 79-149`,
  `app/src/lib/stores/git-store.ts:1114-1134`).

*Coalescing, cancellation and stale-while-revalidate.* Ordinary refresh calls
are not debounced or de-duplicated by timestamp; the old state is simply kept
until fresh data replaces it. The visible consequence is stale-while-revalidate
behaviour without an explicit "syncing" indicator: old files/diff remain on
screen during a status load because state is not cleared before the await, and
the History compare path has an explicit "tip unchanged" short-circuit. On a
cold start there is no cache, so the initial empty state can be shown until the
first status returns. Assisted-commit work adds targeted coalescing — paused
refreshes are stored per repository and latest wins
(`app/src/lib/assisted-commit/readers.ts:52-71, 324-343`), and concurrent
history requests are dropped via `requestsInFight` rather than queued
(`app/src/lib/stores/git-store.ts:126, 234-297`). Obsolete diff reads are not
aborted; their results are discarded by re-checking the selection/ownership
after the await (`app/src/lib/assisted-commit/selection-display.ts:132-217`).
`ExpiringOperationCache` exists but is used only for GitHub avatar URLs, not
repository data (`app/src/ui/lib/avatar.tsx`).

*Invalidation and eviction.* There are no watcher- or mutation-driven
invalidation hooks for individual cached values: a new status replaces the
whole `workingDirectory` and `aheadBehind` after the refresh, a new commit
selection replaces `changesetData`, and a new diff replaces the old one only
when the selection still matches. Since nothing derived is persisted, there is
no cross-restart validation. Cache entries (and loaded commit objects) are
otherwise retained for the app's lifetime; eviction is limited to replacing
with newer values, dropping a diff on selection change, clearing on missing
repository, and transferring/removing entries on repository identity changes.

**Implication for GitSpark:** GitHub Desktop's design is last-known state in
memory plus background re-query, not a result cache with TTLs or persisted
entries. It has no equivalent of a per-file working-directory diff-stat cache
and no per-SHA cache of changeset stats; both would be new ground for the
GitSpark plan. The explicit "never show empty while loading" and visible
refresh indicator requirements go beyond what GitHub Desktop implements.

### 14.2 Compare with GitSpark

Use the perf tooling from 9 and `GITSPARK_TRACE_GIT=1` to record which
repository-derived queries GitSpark repeats during repository/tab/commit/file
switches and snapshots, how many git calls land on the main thread and what
they cost. Identify the results that dominate the perceived delay (diff counts
are the first candidate) and where the UI blocks on them.

**Trace findings (29 Dec 2026, isolated debug build, `GITSPARK_TRACE_GIT=1`,
scripted automation run against a temp repo with three changed files):**
opened the repo, took two automation snapshots, ran two manual refreshes,
switched to History and selected the first commit, switched back to Changes and
selected two changed files. The run made **84 git calls, 0 of them on MAIN**,
for ~5.1 s of subprocess time (debug build; ~60 ms per call on this machine).
Repeated queries were: `config` ×36 (three snapshots × 12: global/repo/local
identity each reading `user.name`, `user.email`, `pull.rebase`,
`init.defaultBranch`), `status` ×13, `rev-parse` ×10, `diff` ×9, `stash` ×4,
`ls-files` ×3, `tag` ×3, `worktree` ×3, `show` ×2, `diff-tree` ×1. The two
automation `snapshot` commands themselves caused no git calls; the repetitions
come from open/refresh/watcher and from the full snapshot's identity and
metadata reads. A refresh no longer reads every changed file's diff up front —
only the selected file's `git diff` appears — but repeated open/refresh still
re-reads the 12 identity config values, tags, remotes, worktrees and the stash
metadata. These are the next candidates for a short-lived repository-scoped
cache or a single combined config read.

### 14.3 Implement caching and invalidation

Design and implement a repository-scoped cache for the chosen results, starting
with diff counts and changed-file stats:
- load from cache instantly when a view opens, then refresh in the background
  (stale-while-revalidate); keep showing the previous result until fresh data
  arrives and indicate the in-progress synchronization in the status bar and
  in the command block, GitHub Desktop-style, without blocking interaction;
- distinguish "not loaded/refreshing yet" from "genuinely empty": never commit
  to an empty-repository or no-diff state while a query that could find changes
  is still pending, and never let a cache miss flash the empty state;
- deduplicate and coalesce concurrent requests for the same key, cancel
  obsolete in-flight work on repo/branch/commit switch, and never block the
  frame thread on git;
- define explicit invalidation triggers (git mutation completion, filesystem
  watcher events, branch/HEAD/worktree switch, repository refresh, config or
  external-state change, repository removal) and keep the key granular enough
  that an operation invalidates only what it affects;
- bound memory and evict old entries, and decide whether anything is persisted
  across restarts with validation against the repository state;
- if a scheduled refresh is useful, justify the interval and make it cheap,
  cancellable and inactive for repositories that are not visible.

If a background refresh fails, keep the last known result visible and surface
the failure through the status/indicator instead of falling back to an empty
repository state.

Correctness comes first: a cached count must match fresh git output after
every mutation, including external edits and worktree/branch switches. Add
tests for invalidation, coalescing and stale-read races, and expose the cache
state through automation where useful.

**Implemented so far:**
- explicit `RepoSyncState::{Idle, Loading, Syncing}` on the active repository;
  first load renders a loading view instead of "No repository selected" or a
  zero-change sidebar, and refreshes keep the previous snapshot on screen;
- status bar and command block show a `Loading repository…` / `Syncing…`
  indicator while work is in flight;
- recently closed tabs keep their last snapshot in a bounded in-memory cache
  (six repositories) and paint it immediately on reopen before refreshing;
- refresh requests are single-flight per active repository: watcher, manual
  and operation refresh requests collapse into one follow-up, and a refresh
  token discards obsolete results; repository switches invalidate the token;
- a refresh first sends a cheap `git status`-only snapshot, which updates the
  changed-file list/branch/ahead-behind immediately, then sends the full
  snapshot; diffs are retained only for files whose status did not change and
  the Changes workspace shows a "Loading diff…" placeholder rather than
  "No local changes" when a changed file has no diff yet;
- open/refresh snapshots no longer compute every changed file's diff: the
  selected file's diff is fetched by the worker-side single-file path, a
  pending per-file request is coalesced, and its result is inserted into the
  snapshot when it lands (AI commit generation gathers diffs on its worker
  instead of relying on the snapshot carrying all of them);
- unit tests cover the stale-refresh token, the status-pass diff-retention
  rule, and that a refresh snapshot defers diffs to the single-file path.

**Still to do:** mutating-operation snapshots (commit/checkout/branch/network)
still use the full-diff path; avoid that too, cache or collapse the repeated
identity config reads found by 14.2, expose cache/sync state through
automation where useful, and complete clean controlled 14.4 measurements
(write results outside the measured repository).

### 14.4 Verify

Re-run the measurements from 9 before/after: repository open, tab/commit/file
switch, snapshot cost and git calls on the main thread. Confirm the cached
views render immediately, values converge to the correct fresh data, and there
is no regression in idle memory or background git activity. Also verify
explicitly that opening/switching to a repository with real changes does not
temporarily (or otherwise) render it as empty without a diff while results are
loading: count such occurrences in a scripted run and check that they drop to
zero in the tested flows.

**Release comparison (29 Dec 2026):** five isolated release runs were compared
with the 25 Dec baseline. Single-repo prefix: 74 git calls vs 75, 0 on MAIN in
both; git subprocess time rose from 3665 ms to 4701 ms (current repo had more
dirty files because measurement outputs were written inside it). Wall-time
medians moved from 2386/2607 ms (open/refresh) to 2609/2993 ms; snapshot and
action timings include snapshot polling and changed repo state, so this is not
a clean before/after proof. Switching tests add: open repository B in a new tab
1645 ms; switch to cached A response 909 ms with 28 changed files immediately
present; switch to cached B response 82 ms with 1 changed file immediately
present; fresh snapshots complete after 2735/1692 ms. Switching adds 88 git
calls, all off MAIN. Details are in `perf/results/comparison-2026-12-29.md`.
Before closing 14.4, rerun with results written outside the measured repo and
confirm the no-empty-state occurrence count in a scripted open/switch flow.

## 15. Force push "Recommended" state after history rewriting

**Status:** Open — depends on amend/rebase/squash/reorder support.

The `Available` force-push state is implemented; see `CHANGELOG.md`. GitHub
Desktop's `Recommended` state after amending, rebasing or squashing a pushed
commit changes the main command to `Force push <remote>` with a menu containing
only Fetch. GitSpark does not implement those history-rewriting operations
yet; wire this recommendation when they land.

## 16. Show changed-file counts in the GitHub Desktop repository picker

**Status:** Done in the plan-14 branch — pending PR.

In the Tabs display, each open repository tab carries the changed-file count,
and overview/background loading populates it. With Repository Display set to
GitHub Desktop the tab strip is not shown, and the Current repository
drop-down lists recent repositories without their counts, so the same
repository looks different in the two displays. Show the last-known
changed-file count next to each repository name in that picker (active
snapshot, parked-tab badge, or the recently closed snapshot cache), without
spawning per-repository refreshes just to paint the list. Keep the count
visible when it is cached and omit the badge only for a genuinely clean
repository or one whose count has never been loaded.
