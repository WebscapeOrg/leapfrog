# Changelog

## 0.2.19 — unreleased

- `leapfrog` uses the checkout that it was started from. An installed command
  keeps using `~/code/leapfrog`, and `LEAPFROG_ROOT` still overrides both.
- Two Git hooks keep Claude session links out of this public repository.
  `commit-msg` refuses such a message, and `pre-push` reads every commit and
  every annotated tag that the remote does not have yet. `hooks/install` adds
  them, also from a linked worktree. It refuses a copy of Leapfrog that is no
  checkout of its own, and a checkout whose Git takes its hooks from elsewhere.

## 0.2.18 — unreleased

- The camera relay configures once and builds without a missing command
  warning on machines without Autoconf Archive.

## 0.2.17 — unreleased

- A failed build leaves the installed programs alone. If activation fails,
  the installer restores the previous programs and service settings.
- Both status commands and the sleep installer check the same six files
  and whether the wake programs can run.
- The Touch Bar checks sound commands and reads back the volume and mute
  state. If reading fails, it keeps the last confirmed values.

## 0.2.16 — unreleased

- The MacBook sleeps again. A closed lid now sleeps on battery and locks on
  the charger, in place of the shutdown it has done since September.
  `system/sleep/` adds two system-sleep hooks, a udev rule and their
  installer, which writes the lid setting last, once everything a sleep needs
  is in place. The first hook is omacom/omarchy#11570's Thunderbolt hook,
  unchanged: it removes the Thunderbolt controllers before a deep sleep and
  rescans them after, so the resume no longer stalls on them and USB-C comes
  back. The second, after a completed deep sleep, sends the T1 the ACPI call
  macOS makes when it wakes (`SOCW(1)`, through `acpi_call`) and then puts the
  Touch Bar panel back in its awake power state if T1Bridge left it parked.
  The call returned 0 and the panel un-parked after all 36 deep sleeps of the
  lid tests. It also keeps the T1's USB wake and an open lid's wake from
  ending a sleep a few seconds in.
- On the charger a deep sleep on this MacBook ends by itself after a few
  seconds, so a closed lid there keeps it awake and locked. The udev rule has
  logind look at a closed lid again when the charger is plugged in or pulled
  out, so pulling the charger with the lid shut puts the MacBook to sleep.
  Telling the T1 before the sleep (`SOCW(0)`) did not change that and is not
  included.
- `system/sleep/install repo` switches T1Bridge to its authors' signed package
  repository, so Omarchy updates keep it current, and keeps that repository
  through `omarchy refresh pacman` with an Omarchy hook.
- A critically low battery now shuts the MacBook down. UPower's default asked
  for suspend-then-hibernate, which the MacBook cannot finish.
- `sudo system/sleep/install remove` puts the shutdown back.
- `leapfrog status` shows whether the sleep hooks are installed and what a
  closed lid does; `leapfrog sleep` shows what the hooks did this boot.

## 0.2.15 — unreleased

- The post-commit hook works again. The rewrite that took machine names out of
  this repository's history also rewrote the hook's machine check, its
  checkout path and its unit name into text that matches nothing, so
  `hooks/install` would have installed a hook that never starts the ship sync.
  The hook now reads the unit from the clone's own Git config
  (`leapfrog.shipSyncUnit`), which is never committed, and does nothing
  without it or when the unit does not exist.
- `install.sh` no longer looks for the renderer's old name. The same rewrite
  had turned that name into a path with a space in it that cannot exist, and
  the rename it was cleaning up after finished long ago.
- `script/check` passes on the MacBook again. With guard v1.9 in the live
  plugin, reversing v1.8 failed a hunk but still removed the guard's
  marker, and the check took that half-reversed file as its unguarded base, so
  every newer guard failed to apply and the check stopped. A candidate now
  counts as the one the plugin carries only if all of it reverses and the
  marker is gone.
- The README's section on the main machine's mirror, and two comments, read
  as sentences again.

## 0.2.14 — 2026-11-10

- The lock screen lets go of the fingerprint reader while the screen is dark.
  An unattended lock screen asked the reader for a finger every 30 seconds,
  and every round switched the T1's biometric keybag off and on, about 120
  times an hour. Twice one of those switches failed and the keybag service
  then refused until a reboot, taking Touch ID with it. The reader now follows
  the camera's rule: no round on a dark screen, the running round dropped when
  the screen blanks, and a fresh one when the lock screen sees it come back.
  Until a key or the trackpad reaches it, a screen that wakes by itself (a
  resume, the idle service ending its cycle) does not listen for a finger yet.
  This ships as guard v1.9, a new candidate, so a plugin on v1.8 upgrades.
- `script/check` reads the newest candidate out of `lock/install` instead of
  naming it in nine places, and proves an upgrade by comparing the whole file
  with a fresh tree carrying the newest guard. A marker check could not tell
  v1.8 from v1.9.

## 0.2.13 — 2026-11-10

- The agents' working notes under `docs/` stay out of git. They hold private
  details and this repository is public. Nothing under `docs/` has ever been
  committed, and `.gitignore` now keeps it that way. `script/check` also fails
  if any file there is tracked, because an ignore rule does not stop a forced
  add or a file tracked before the rule.

## 0.2.12 — 2026-11-09

- `script/check` gives the same answer on every machine. Its fixture for the
  original fingerprint guard came from the lock plugin's `HEAD`, which is
  whatever that machine last pulled: the MacBook's stops at 1.5.5 and the case
  passed, the main machine's is at 2.0.9, where one of the guard's six hunks no longer
  applies, and the case failed before it tested anything. The fixture now comes
  from plugin commit `08c454f`, which the guard applies to and both machines
  hold.
- A guard that no longer fits the local plugin is now reported. Two `patch`
  calls ran with their output discarded under `set -e`, so `script/check`
  stopped with exit 1 and no message.

## 0.2.11 — 2026-11-09

- Touch ID comes back after a wake. The fingerprint circuit breaker latched for
  the rest of the lock, and a wake trips it every time: the system-sleep hook
  restarts fprintd under a PAM conversation that began before the sleep, so the
  first failure reads "fprintd name owner changed during operation" and the
  retries meet a T1 that is still resetting — three fast failures about three
  seconds after every wake. The breaker now opens for a cooldown instead of
  latching: fifteen seconds, doubling to a minute, cleared by a service that
  answers properly again. The unbounded PAM loop it exists to stop is still
  stopped, at most one attempt per cooldown, but the circuit closes on its own
  once the service is back. Password unlock was never affected.
- The guard can upgrade a plugin that already carries an older guard. The new
  breaker ships as a third candidate rather than a rewrite of the second,
  because rewriting one in place leaves every machine holding it with the
  marker present and nothing that reverses — which reads as part-patched and
  stops the whole ship sync. A whole but superseded guard is now reversed and
  replaced with the newest, reported as "upgrading from <patch>".
- `script/check` derives its unguarded base from whichever candidate the local
  plugin carries rather than assuming one, and refuses a guard that reports
  "current" for an older candidate instead of upgrading it.

## 0.2.10 — 2026-11-02

- A missing or unreadable `lock/patch-checksums.txt` is reported by the guard
  rather than by bash. Reading the manifest with `while read` left bash to
  announce it — full path, no `leapfrog-lock:` prefix — into the ship sync's
  note, which is the kind of raw output the guard exists to keep out of it. The
  grep this replaced in 0.2.9 had swallowed that with a redirection.
- A patch file whose checksum simply differs no longer says "has 1 matching
  line(s) … expected one", which read as a contradiction. A manifest that names
  a file the wrong number of times and a file that does not match its recorded
  checksum are now two sentences.

## 0.2.9 — 2026-11-02

- The checksum manifest must name each patch file exactly once. Matching a
  whole line is satisfied by any matching line, so a manifest listing a
  candidate twice — the right hash and a truncated file's hash, which is what
  appending `sha256sum` output to the file produces — let the truncated patch
  install itself and delete the backup. Only an unchecked manifest edit could
  reach it, since `script/check` fails such a file, but it was reachable.
- `script/check` runs its corrupt-candidate case against an unguarded tree as
  well as a guarded one, so the forward probe is covered there and not only
  the reverse one.
- Corrects 0.2.7: the claim that `script/check` refuses a guard letting patch's
  own words reach stdout past a probe held for the reverse probe only, because
  that case built a guarded tree and nothing else.

## 0.2.8 — 2026-11-02

- Each circuit-breaker patch file is checksummed before it is used: its whole
  `sha256sum` line must appear in `lock/patch-checksums.txt`, which also refuses
  a candidate the manifest does not list. Handing the manifest to `sha256sum
  --check` is not enough — without `--strict` it skips a malformed line with
  only a warning and still exits 0, so a hash shortened by one character let a
  truncated patch install itself. No structural test can catch a patch file cut
  short at a hunk boundary: such a file applies cleanly and reverses cleanly,
  so the plugin is left part-patched while every probe reports success — the
  first three hunks of the v1.7 patch applied twice read "changed" and then
  "current" on a tree that was never whole. The cost is deliberate: editing a
  patch file means updating the checksum file in the same change, and
  `script/check` fails when the two disagree.

## 0.2.7 — 2026-11-02

- The lock guard no longer trusts the marker alone. `fingerprintFastFailures`
  is added by hunk 1, so a tree where that hunk applied and the other five
  did not carried the marker while the circuit breaker was not wired up, and
  the guard called it "current" — leaving the 250 ms PAM retry loop in place.
  Being whole is now proved by reverse-dry-running the candidates, and a
  part-patched tree stops the run and lists the hunks that are missing, since
  no further forward apply would repair it.
- Both probes triage patch's exit codes the same way. Reading every non-zero
  exit as an answer about the tree meant a failure of patch ITSELF — an
  unusable temporary directory, a truncated patch file — turned a wholly
  guarded plugin into "only partly applied" and failed the ship sync. A
  patch that cannot be used is now loud and names the file, whether the tree
  is guarded or not; the two cases used to disagree.
- The apply no longer leaves a backup. `--no-backup-if-mismatch` stops patch
  writing `Service.qml.orig` beside the live plugin, which its default did on
  every run because the hunks land at large offsets, and a leftover from an
  earlier run is removed — including a dangling symlink, and without the
  tidy-up ever being able to stop the guard. That removal is below the lock
  gate on purpose, because a write to the live plugin directory while the
  session is locked has crashed a shell before, and below the manifest check,
  so nothing is deleted in a directory the run then refuses.
- The apply's own output is captured and shown only when it fails. A
  successful apply can still be chatty — a read-only `Service.qml` in a
  writable directory draws "trying to patch anyway" — and that line in the
  ship sync's note is the same false alarm 0.2.6 was released to stop.
- The lock gate can no longer be walked past. Without `omarchy-shell` the
  lock state cannot be proved, and an unprovable state is now treated as
  locked rather than as safe; both paths are normalised before they are
  compared, so a trailing slash on the live directory no longer makes the
  live tree look like an inert staging copy.
- Smaller: a plugin that is already guarded on a machine missing one of the
  patch files now fails rather than reporting "current", because the files
  are checked first; and an unreadable `Service.qml` is reported instead of
  leaking grep's own error.
- A refused tree keeps its backup. The tidy-up runs only once the run has
  something true to report — a tree proved whole, or an apply that succeeded —
  because deleting the backup while rejecting a part-patched plugin takes the
  file away exactly when someone needs it. A failure to remove it is reported
  on stderr, so a successful run's stdout stays the single line the sync reads.
- `script/check` now also refuses to pass a guard that accepts a part-patched
  tree, one that accepts a MARKER-ONLY tree (the only case that enforces
  `--forward` on the reverse probe; a hunk-1-only tree is refused either way),
  one that accepts an unusable candidate patch instead of refusing it, one that
  does not defer when `omarchy-shell` is absent or the session is locked — read
  as the output being exactly the deferred line, the service file's hash
  unchanged and a planted backup still present, because a guard that prints
  "deferred" and then patches anyway passes a weaker test — one that lets
  patch's own words reach stdout past a probe, and one that prints anything beyond the single
  expected line on a clean apply or on `current`. Its lock cases say plainly
  when they are skipped, rather than passing in silence. The lock-gate case runs
  under a fake `HOME`, so the real plugin cannot be reached by any build.
- Smaller still: `--plugin-dir` is refused when it names nothing, and `realpath`
  is given `--`, so neither an empty nor a dash-leading path leaks realpath's
  own error; and a
  patch that cannot be used says so without blaming the patch file, since an
  unusable temporary directory lands there too.

## 0.2.6 — 2026-11-02

- Stopped the lock guard's patch probe reaching the caller. `lock/install`
  picks between the pre-v1.7 and v1.7 circuit-breaker patches by dry-running
  each, and the first one fails a hunk on a current plugin, which is the
  normal path. patch printed `1 out of 6 hunks FAILED` on stdout, and the
  ship sync folds that stream into its note, so a run that applied the v1.7
  patch and exited 0 read as a failed lock guard. Each probe's output is now
  held back and shown, named by candidate and with every failed hunk and its
  line, only when no candidate fits — the case where knowing what moved
  upstream is the point. The success line names the patch it applied.
- The guard no longer skips a candidate it could not use. patch's exit codes
  are triaged rather than merged: hunks that do not fit stay quiet, while a
  corrupt or truncated patch file stops the run and says so. A missing,
  empty or unreadable candidate is refused outright, which also closes a
  standing hole where an empty patch file dry-ran clean, was selected, and
  the script reported a change it had not made.
- `script/check` now also runs the guard against an unguarded stage. The
  copy it made of the live plugin is already guarded, so the run took the
  "current" early exit and never reached the probes, which is how the leaked
  line went unnoticed.

## 0.2.5 — 2026-10-01

- Replaced the workspace tile with a printscreen button between the
  volume-up and Fn buttons, leaving thirteen equal-width buttons centred as
  one row. The scissors-icon button opens the same Omasnap screenshot flow
  as the keyboard's SUPER SHIFT S and Print keys: it asks Hyprland to exec
  the script, which works from the renderer's boot-time environment where
  `WAYLAND_DISPLAY` is never set. Removed the workspace reading that only
  the tile used.

## 0.2.4 — 2026-09-18

- Fixed the Touch Bar's workspace tile reading DESKTOP after every boot. The
  renderer starts with the user's systemd manager, before Hyprland exists, so
  it never inherited the variable `hyprctl` uses to find the compositor. It
  now asks `hyprctl` for the first running Hyprland instance on every
  refresh, so the tile shows the workspace within a second of Hyprland
  starting and keeps working after a compositor restart.

## 0.2.3 — 2026-09-13

- Replaced the Touch Bar's return-to-stock button with keyboard backlight
  controls. They sit just right of the workspace tile, which keeps that tile
  centred between six actions on either side, and their icons follow the
  illumination keys on Apple keyboards: three rays over a dashed bar, short
  for dimmer and long for brighter. Each press moves the keyboard in 10%
  steps, through T1Bridge when it offers the keyboard backlight and through
  `brightnessctl` otherwise. The stock renderer is still one `leapfrog stock`
  away.
- Button groups now alternate between the theme's selection and accent fills
  by position rather than by a fixed colour per control, so neighbouring
  groups always stand apart. The Fn row alternates the same way.

## 0.2.2 — 2026-09-13

- Kept the Touch Bar renderer alive through a cold boot. The T1 hardware can
  take half a minute to answer after the launcher starts the renderer, and a
  single refused connection made the renderer exit, which left T1Bridge on its
  built-in bar until the next manual restart. The renderer now waits up to 90
  seconds for the hardware and reconnects for the rest of the session, so a
  suspend or a hardware hiccup no longer costs the Omarchy bar either.

## 0.2.1 — 2026-09-10

- Added an inert staging-tree mode for the main machine, so the exact marketplace
  lock plugin is guarded before it is copied to the MacBook.

## 0.2.0 — 2026-09-10

- Prevented an unavailable T1 keybag service from causing an unlimited
  lock-screen fingerprint retry loop. Three immediate PAM failures now pause
  Touch ID for that lock session while password unlock remains available.

## 0.1.0 — 2026-09-09

- Named and collected the T1Bridge integration as Leapfrog.
- Added the Omarchy-themed Touch Bar renderer, FaceTime camera relay, Touch ID
  PAM configuration, theme gallery, installers, and status command.
