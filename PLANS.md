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

**Status:** Open — not reproduced yet

The app quit after clicking **+** (top-right) and then **Add in the** folder
picker: the folder picker opened, then the application exited. It happened
twice, but a repeat attempt on the same scenario did not reproduce.

Next steps:
- reproduce on the current build and capture the panic / log output;
- audit the `+` → `Add` → folder-pick flow in `src/ui/repository_dialog.rs`
  and the platform file-dialog callback for unwind / lifetime hazards;
- add a regression test or an e2e step once the cause is known.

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
`--box-background-color`; the tokens now distinguish those. The native Windows
title bar also follows the palette now (DWM immersive dark frame), which is
what made it stay white above a dark app.

Still to do: compare both families and all three appearance values side by side
with GitHub Desktop after the next build, especially the toolbar/title-bar
composition in the light theme.

## 3. Fetch Origin button state for a new local branch

**Status:** Open

When a new branch is created and does not exist on the remote yet, the
**Fetch Origin** button should behave like GitHub Desktop's: reflect the
pending new-branch state (the icon/tooltip for the branch that has not been
published) instead of looking like a plain fetch. Match GitHub Desktop's
toolbar button state, label, and icon.

Work:
- define the new-branch state in the toolbar state model;
- render the same icon/tooltip and click behavior as GitHub Desktop;
- cover the transition from "new local branch" to "published" in a test.
