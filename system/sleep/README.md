# Sleep on the MacBook

The MacBook (MacBookPro14,2, Apple T1) did not come back from a single sleep
in September 2026, so its own logind setting (`30-macbook-lid.conf`) has shut
it down on a closed lid since 3 September. Other owners of these Macs have
since found the causes. The installer here fixes two of them and then makes a
closed lid sleep on battery and lock on the charger.

| Problem after a deep (S3) sleep | Fix in this folder | Source |
| --- | --- | --- |
| The resume stalls for up to two minutes on the Thunderbolt controllers, then USB-C is dead until a reboot; with the lid shut they also wake the Mac every ~45 s | `thunderbolt-remove-rescan`, byte-identical to omacom/omarchy#11570 at 3aab5a0 (MIT, by bjhinkle; `script/check` pins its checksum), tested there on a MacBookPro14,2 with this MacBook's firmware 529.140.2.0.0 | [omacom/omarchy#11570](https://github.com/omacom/omarchy/pull/11570) |
| The Touch Bar and Touch ID stay dark: nothing tells the T1 the Mac is awake, and T1Bridge leaves the panel parked | After a completed deep sleep, `leapfrog-sleep` starts `leapfrog-touchbar-wake` in its own unit. It calls ACPI `\_SB.PCI0.XHC1.RHUB.ASOC.SOCW(1)` through `acpi_call`, as macOS does on waking, then writes the panel's awake state (HID feature report 3 on the iBridge's interface 6) if it is still parked |  [standardagents/t1bridge#18](https://github.com/standardagents/t1bridge/issues/18), [#47](https://github.com/standardagents/t1bridge/pull/47), [#49](https://github.com/standardagents/t1bridge/pull/49) |
| On the charger a deep sleep ends by itself after 6 to 18 seconds, with no wake source the kernel can name, and with the lid shut logind sleeps it again about every 35 seconds; each short sleep leaves USB-C off | None found yet. A closed lid on the charger keeps the MacBook awake instead, locked by Omarchy's own lid-close binding, and `90-leapfrog-lid-recheck.rules` has logind look at the lid again when the charger is pulled, so the MacBook then sleeps on battery | The lid tests on 2 and 3 November (21 sleeps in four lid closes, battery charging or full); the same on another MacBookPro14,2, [olofd/omarchy-macbookpro-a1706#1](https://github.com/olofd/omarchy-macbookpro-a1706/issues/1); asked in [#11570](https://github.com/omacom/omarchy/pull/11570#issuecomment-6611109849), where the first lid-closed sleep on the charger after a fresh boot held 4 of 4 on the author's 14,2 |

On this MacBook the ACPI call returned 0 and the panel read un-parked after
each of the 23 deep sleeps in the lid tests of 2 and 3 November and the 13 of
14 November, and the Touch Bar was lit and Touch ID worked when the lid
opened. Those tests ran the hook with the `SOCW(0)` experiment described below
still in it. With the experiment switched off, as it was for the first three
lid closes of 14 November, that hook takes the same path as the one here,
which differs only in having the experiment's code removed. A report of 0x02 means un-parked, not proven lit. Before that, the
only reports of the call were from a 15-inch (MacBookPro14,3), where an
earlier one had it freeze the Mac (standardagents/t1bridge#18).

The lid test of 14 November checked the whole setting: with the lid shut on
the charger the MacBook stayed awake and locked, pulling the charger put it to
sleep, plugging the charger back in woke it, and a fingerprint unlocked it
after a wake.

Telling the T1 before a deep sleep that the Mac is going to sleep
(`ASOC.SOCW(0)`, as the older `apple_ibridge` driver does and
standardagents/t1bridge#58 proposes) was tried on 14 November and did not stop
the charger sleeps ending early: the MacBook woke itself every 34 seconds or
so, ten times, with GPE 0x32 and 0x33 each rising by one per sleep, as before.
In that 14,2's tables those are the Thunderbolt hot-plug handlers
(omacom/omarchy#11570), so a rise alone does not show what ended a sleep. The
experiment is not part of the hooks.

Light sleep (s2idle) on the charger was considered and set aside. The
MacBookPro14,2 owner in olofd#1 uses it there (one 67-second sleep held, with
the `tb_ar_shim` module loaded), but on other models in this family it lost
both Thunderbolt controllers or hung (omacom/omarchy#11570: a MacBookPro14,3
and a 14,1), and pulling the charger during a light sleep would not wake it,
since the kernel raises no wakeup for a charger change.

`leapfrog-sleep` also turns off two wake sources for the length of an S3
sleep, and restores them afterwards: the T1's USB wake, and the lid's wake when
the sleep starts with the lid open. Both are reported to end a sleep a few
seconds in. A sleep started by closing the lid wakes when the lid opens; one
started from the menu with the lid open wakes from the keyboard, trackpad or
power button, not from opening the lid again.

The installer also makes a critically low battery shut the MacBook down
(`upower-critical-poweroff.conf`). UPower's own choice there is
suspend-then-hibernate, which it asked for on 17 September; the hooks above act
only on a plain suspend, and the MacBook cannot hibernate yet.

## What it costs

- **A long sleep on battery can run the battery flat.** Nothing wakes the
  MacBook to shut it down: its RTC alarm does not bring it out of deep sleep,
  so suspend-then-hibernate cannot work, and UPower's critical-battery
  shutdown runs only while it is awake. A suspended MacBook of this age ran
  flat overnight on 1 and 2 September. Hibernation is the fix for that and is
  a second step, not covered yet.
- **Touch ID's limited restarts go faster.** T1Bridge 0.1.12's keybag service
  can be started about 68 times per boot before it stops for good, and each
  wake restarts it once or twice. Until T1Bridge fixes that, a boot with many
  lid closes runs out of Touch ID sooner; a reboot resets it, and the password
  always works.

Not fixed here: Wi-Fi. The known failure is 5 GHz after a sleep on battery,
and this MacBook has no 5 GHz today (no BCM43602 NVRAM, omacom/omarchy#7671),
so its 2.4 GHz connection is what the lid tests checked. The driver fix is on
the Linux wireless list.

## Install

From the Leapfrog checkout:

```sh
sudo system/sleep/install repo   # T1Bridge's signed package repository
omarchy update                   # brings T1Bridge to the repository's version
sudo reboot                      # onto the new T1Bridge (and any new kernel)
sudo system/sleep/install        # acpi_call, the sleep hooks, the lid re-check, the battery setting, the lid setting
```

Run them from a visible terminal; `omarchy update` asks for sudo itself. The
reboot comes before the hooks so that acpi_call is built for, and loaded into,
the kernel that is running, and so that a problem with the new T1Bridge shows
up before anything about sleep has changed.

The lid setting is written last, once everything a sleep needs is installed:
`/etc/systemd/logind.conf.d/40-leapfrog-lid-sleep.conf`, which comes after the
machine's own `30-macbook-lid.conf` and so replaces its shutdown with
`HandleLidSwitch=suspend` and `HandleLidSwitchExternalPower=lock`.

`install repo` checks the signing key's fingerprint
(`35B166F78B063B04DE1E3D913E6C4216EB03D371`, as T1Bridge's README gives it)
before trusting it, writes `/etc/pacman.d/standardagents.conf`, adds its
`Include` at the end of `/etc/pacman.conf` (backing the old file up under
`/var/backups/leapfrog/`), and installs an Omarchy `pre-refresh-pacman` hook.
Being last, the repository can add T1Bridge's packages but cannot stand in for
an Arch or Omarchy package of the same name. `omarchy refresh pacman` rewrites
`/etc/pacman.conf` and then runs that hook, which puts the line back before the
package transaction.

This installer is separate from `system/install`, which leaves a root recovery
shell open because a broken PAM file can lock sudo out. Nothing here touches
authentication, so these steps run one at a time instead. A failed wake is
undone by holding the power button.

## Check

```sh
sudo system/sleep/install status   # what is installed and what a closed lid does
leapfrog sleep                     # after a wake: what the hooks did this boot
leapfrog sleep -1                  # the boot before, where a failed wake leaves its trace
```

## Undo

```sh
sudo system/sleep/install remove
```

That removes the lid setting, so a closed lid shuts the MacBook down again,
and the hooks, the lid re-check and the battery setting.
`acpi_call-dkms` and the T1Bridge repository stay; the command prints how to
remove them.
