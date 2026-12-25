# GitSpark Plans

Working list of follow-ups agreed with the user. Not a release changelog —
items move here until they are implemented, then they land in `CHANGELOG.md`.

## Workflow

- `master` is the stable line of the fork. **Do not push directly to it.**
- Do work in feature branches (`feat/...`, `fix/...`) and push them to `origin`
  (the `yunatel/GitSpark` fork).
- Changes reach `master` through a pull request from a feature branch.
- Before opening or merging a PR, refresh the branch with upstream:
  ```powershell
  git fetch upstream
  git merge upstream/master
  ```
- To update fork `master` itself from upstream without extra features:
  ```powershell
  git fetch upstream
  git switch master
  git merge --ff-only upstream/master
  git push origin master
  ```
- The GitHub Desktop theme is being developed on
  `feat/github-desktop-theme`.

## 1. Crash when adding a repository

**Status:** Fixed

The app quit after clicking **+** (top-right) and opening the folder picker.
Cause: `rfd`'s synchronous `pick_folder()` ran on the UI thread and spun the
OS dialog's message loop there. When a repository load or the update-check
timer completed while the dialog was open, Windows dispatched GPUI's queued
work back into the app, a re-entrant `AppCell::borrow_mut` panicked, and the
panic crossing the window procedure aborted the process (`0xC0000409`).

The folder picker now uses `rfd::AsyncFileDialog`, which runs the dialog on its
own thread and resolves back onto the UI thread once the user chooses a folder.
This applies to add repository, the Create/Clone "Choose…" buttons and Add
worktree.

## 2. Add themes that match GitHub Desktop

**Status:** Implemented and under visual refinement (`feat/github-desktop-theme`)

GitHub Desktop itself ships **Light**, **Dark**, and **System** (following the
OS); its palettes come from `app/styles/_variables.scss` (light) and
`app/styles/themes/_dark.scss` (dark). GitSpark now keeps its Zed One family
and adds **GitHub Desktop** as a second theme family: Settings ▸ Appearance has
a Theme family picker (Zed One / GitHub Desktop) alongside the existing
Light / Dark / System switch. The family is persisted in
`AppSettings.theme_family` and is orthogonal to `appearance`.

Implemented:
- `src/ui/theme.rs` gained `ThemeFamily`; every family-dependent token picks
  per family and arm, and the GitHub Desktop values are transcribed from the
  source SCSS (Primer v4 resolved).
- The GitHub Desktop light toolbar stays dark, with dedicated
  `toolbar_text()` / `toolbar_text_muted()` tokens; the toolbar, title bar,
  repo tabs, update indicator and repo-selector header follow those.
- Settings ▸ Appearance has the new family picker, the appearance cards preview
  the active family, and automation exposes `settings-theme-family-zed` /
  `settings-theme-family-github-desktop`.
- `design.md` §13.1 and `AGENTS.md` document the mapping; `CHANGELOG.md`
  records the change.

Visual pass against the installed GitHub Desktop 4.0.1 (dark and light) found
and fixed a second surface-mapping mistake: GitHub Desktop's sidebar, dialogs,
changes headers, commit form and inputs are not all `--box-background-color`.
The sidebar/dialog surface is `--background-color`, the changes header and
commit form are `--box-alt-background-color`, and inputs are
`--box-background-color`; the tokens now distinguish those. Windows now draws
its own title strip instead of the native one (see item 3), so the pale system
frame that did not follow the app is gone.

Still to do: compare both families and all three appearance values side by side
with GitHub Desktop after the next build, especially the toolbar/title-bar
composition in the light theme.

## 3. GitHub Desktop-style menu bar in the window chrome

**Status:** Implemented on `feat/github-desktop-theme` — visual refinement ongoing

Windows and Linux now draw the GitHub Desktop menu strip (`File`, `Edit`,
`View`, `Repository`, `Branch`, `Help`) as the top row of the client area.
On Windows the native title bar is gone and custom minimize / maximize-restore
/ close buttons live at the right end of that strip; repository tabs moved to
their own row below. Settings moved to `File ▸ Options` (macOS keeps its app
menu), and Windows/Linux primary shortcuts now use `Ctrl` instead of `Win`.

Remaining polish:
- decide how much of GitHub Desktop's menu layout to mirror item by item
  (e.g. `Find` in Edit, `Worktrees` in View);
- keyboard navigation of the top-level menu bar (Alt/arrows);
- check Windows snap/taskbar behaviour of the frameless window;
- decide whether Linux should also use client-side window controls (currently
  it keeps the window manager's frame and only adds the menu row).

## 4. Configure commit options (the gear in the commit form)

**Status:** Open

GitHub Desktop's gear button in the commit form opens a commit-options
popover; GitSpark's gear used to open Global Settings instead, which is the
wrong action. Settings now live in `File ▸ Options`; the gear is temporarily
omitted. Next: port GitHub Desktop's "Configure commit options" popover and
put the gear back there.

## 5. Progress bar on the Fetch origin button

**Status:** Open

While a fetch (and the other network actions) is running, GitHub Desktop shows
a progress bar across the background of the Fetch origin button. GitSpark
already has an indeterminate sweep for push/pull, but it is not drawn for
Fetch, and the visual does not match GitHub Desktop's button background bar.
Make the progress treatment consistent for Fetch, Pull, Push, Publish branch
and Publish repository, using GitHub Desktop's appearance as the reference.

## 6. Smoothly stop the Fetch rotation animation

**Status:** Open

The Fetch icon currently spins with a repeating animation and snaps back to
its original orientation when the request finishes. GitHub Desktop lets the
rotation decelerate into the starting position. Animate the final rotation
back to 0° (or otherwise ease it out) instead of abruptly removing the
animation, and make sure the same treatment applies when switching between
Fetch/Pull/Push states.

## 7. Dim menu-bar text when the window is inactive

**Status:** Open

In GitHub Desktop, the `File`, `Edit`, `View`, `Repository`, `Branch` and
`Help` labels dim when the window loses focus. GitSpark's custom menu strip
currently keeps the active-window colours. Track window activation and apply
the inactive/muted menu-bar text colour (including hover/open states) to match
GitHub Desktop.

## 8. Publish branch split button and dropdown geometry

**Status:** Open

The Publish branch control should match GitHub Desktop's split-button shape:
the main part labelled `Publish branch` and a narrow chevron button on its
right for opening the dropdown. The `Fetch origin` dropdown should align with
the button and match its width (the button's side), rather than using the
current fixed network-dropdown width. Reuse the existing network dropdown
behaviour and verify the split button in both the unpublished and published
states.

## 9. Current Worktree dropdown covers the panel splitter

**Status:** Open

When the Current Worktree dropdown is open, a horizontal/vertical line —
probably the resizable-panel grid splitter — can render across the dropdown
instead of behind it. Check the overlay z-order and hit-testing against the
splitter, and make the dropdown render above the splitter (or temporarily
disable the splitter while the picker is open) without breaking window
resizing or dropdown dismissal.
