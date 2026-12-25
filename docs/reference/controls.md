<!-- SPDX-FileCopyrightText: 2026 SIDOU contributors -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Controls

How the live instrument is played from the FM-1's panel and over MIDI. Button names are
fm1-emu's and Felucca's ids (`platform/fm1/VENDORED.md`); the printed labels may differ,
see [hardware-test.md](../hardware-test.md). The CHIP view (below) edits the chip's profile,
its character and the effect slots; the EDIT layer stays as a shortcut to the slots in every
view.

## At power-on

The full boot sequence (about 10 s) plays once when the saved firmware version is missing or
differs from the installed version. Once the current version has been saved, later boots
show only the title card (about 1.2 s). Both play over LIVE while the instrument already
plays. **Any button or encoder** skips the boot and does nothing else; **a note** (from the
keys or MIDI) skips it and plays. **HOME held while powering on** always plays the full
sequence; letting HOME go does not skip it, and anything after that does. Without HOME held,
a HOME press skips it like any button. Allow the settings save to finish before powering
off; a foreign store cannot remember the version ([Settings and STORE](#settings-and-store)).

**The first-run tour.** After that full boot, when the version changed and HOME was not what asked
for it, three large toasts lead the way, 1.6 s apart: **TURN K1** (until the cutoff or the
selected effect slot's amount changes, or 8 s), **PRESS ENV** (until [LAB](#lab) shows, at its
ENVELOPE page, or 8 s), then **HOLD HOME FOR HELP** (until a [help card](#help) opens, or
8 s: over LAB it is LAB's card). Doing what a toast asks ends it at once; a help card opened on the way ends the tour. The
tour is not saved: the version is, after the boot, so the next power-on has none, and a boot
with HOME held or a normal boot never has one.

**OCT- alone held while powering on**, for about a second, enters the chip's ROM boot mode
(UBOOT, `WL82 UBOOT1.00` on USB): the recovery route that needs nothing of SIDOU but its first
instructions. The screen stays black (the backlight goes off), and `tools/fm1-unbrick-mac` or
MvaveFM1Unbricker can then restore a package ([hardware-test.md](../hardware-test.md), section 0).
It is the first thing the firmware does at power-on, before an unfinished install is handed
back to the update loader, memory, the boot guard, the screen, sound, USB and the stored settings, so nothing they do can stop it. The keys are read
21 times over the second, and every reading must show OCT- and no other button or note key;
let go, or press anything else, and the boot goes on as usual (a normal boot spends 0.3 ms on
the first reading). Switching off and on leaves the ROM boot mode with nothing written. The
checklist's dying builds (`SIDOU_TEST_DEATH`) leave it out: there OCT- at power-on is theirs
([hardware-test.md](../hardware-test.md), section 10).

## Routing

Each button press and encoder turn goes, in this order (`app/views.h`):

1. **a capture:** a view waiting for one control (M1d's MIDI learn, the boot animation)
   sees everything first, HOME included, so HOME can cancel it; it ends when its
   view closes;
2. **global:** HOME's press only starts it, and on its release it opens the menu from LIVE and goes back one view anywhere else (held 600 ms it opens the [help card](#help) and the release does nothing); SAVE
   saves on a clean release, or held with a knob opens MIDI learn over any view; SAVE held
   with HOME consumes HOME ([SAVE](#save)); SEQ, PLAY and REC are the song views' ([below](#song-views)),
   in every view, but for PLAY while a `.sid` tune is loaded: it is the tune's
   ([SIDS and NOW PLAYING](#sids-and-now-playing));
3. **the view on top:** the menu, the MIDI page, CHIP and the song views take SELECT and ALGORITHM (INSTR only SELECT, with K1 and K2); SCENE takes SELECT and ALGORITHM; NOW PLAYING takes ALGORITHM and, while a tune plays or is paused, K1-K4 without EDIT (the [tweaks](#sids-and-now-playing));
   LIVE takes SELECT (the knob row's page), ALGORITHM (the profile, or a slot's algorithm), ARP (the [chord arpeggio](#chord-arpeggio)), K1-K3 while ARP is held and, on a slot's page, K1-K4; the status screen takes SELECT (its page); the glyph sheet and About take nothing; MIDI learn's frame passes
   them to the CHIP view under it, and to no other;
4. **the panel:** everything else plays the instrument as below, in every view. K1..K4 turn
   the page of the view that shows: CHIP's focused section on the CHIP view (on top or under
   MIDI learn's frame), LIVE's knobs in every other view.

The note keys and MASTER always play, whichever view shows, but for two layers before the
panel: **GLO held** (or latched) turns the leftmost six keys into the song's mutes and solos (a
`.sid` tune's while one is loaded), and in a **song
view** the keys audition the song's instrument ([Song views](#song-views)). The effect-slot shortcut (EDIT
+ K1-K4, SCL) works in every view, the CHIP view included ([CHIP](#chip) says why it stays), except where
a view takes the knobs for itself: TRACKER with REC on (K1-K4 edit the cell under the cursor, and
record the filter while the song plays), STEP with a step held (the step's locks) and on its GROOVE
page, and K1 and K2 on
the ORDER, INSTR and TABLE pages (the entry's value). STEP's EDIT + SCL and EDIT + ARP are DICE and
MUTATE ([STEP](#step)).

## Which chip the keys play

SIDOU has two SID chips, A and B. The panel and MIDI play **the keys' chip**:

- **no song playing:** chip A, exactly as with one chip;
- **a song playing on chip A:** chip B, on top of the song (KEYS **AUTO**, the default), or
  chip A with KEYS **A** (SETTINGS): a key then takes a voice from the song while it sounds, the
  song keeps the filter and the chip's volume register (K1 and K2 do nothing on it; MASTER
  still scales the whole output, song included) and its chip setup.

The keys' setup (the chip model, the profile, the character controls and the envelope mode)
travels with the keys: chip B always holds it, prepared in the background after every change,
so a key sounds the same on either chip. LIVE's ALGORITHM on TONE, the CHIP view's profile and
character, and the chip CCs change the keys' setup. When a song starts the keys move to chip B (held keys sound
again there); when it stops they move back to chip A once it has the keys' setup again and no
key is held. LIVE says **KEYS:B** in its bottom band while the keys play chip B; the status
screen shows both chips and marks the keys'. With KEYS **AUTO** (the default) the keys play chip B
while a song plays and chip A otherwise; with KEYS **A** they stay on chip A. KEYS persists with
the settings.

### SPREAD

**SPREAD** in SETTINGS sets the two chips apart in stereo, as on a two-SID (HardSID, 2SID)
setup: chip A to the left, chip B to the right. **OFF** (0, the default) is mono, the sound as
it always was; ALGORITHM steps it by 10 % to **100%**, where chip A is on the left alone and
chip B on the right alone. Between, each chip moves out from the centre at equal power (it is
as loud at every setting; at 100 % its side is +3 dB, the other silent). SPREAD separates the
chips, so it acts only while both sound: a song on both chips, or a song on A with the keys on B,
sits apart, and a chip sounding alone (a song with no keys, the keys with no song, chip B out of
use) stays in the centre at any setting, as at OFF. The separation glides in over about 0.1 s
as the second chip starts and back out once one has been quiet for about 50 ms (a chip sounds
while one of its envelopes is above about -24 dB, and stops under about -36 dB), so the gaps
between a phrase's notes leave the image still. CC 117 and NRPN 0/4 set it from MIDI, 0..100 % at full
resolution ([MIDI](midi.md)); it is saved with the settings (schema 6), not with a preset.

The effect slots keep it: their dry sound stays spread, and their wet sound is made from both
chips together (as the FX slot's always was: [decision record 0004](../decisions/0004-effect-algorithms.md),
"The output stage: CHIP SPREAD"), so a reverb or a delay adds its own stereo tail around the spread pair,
and a slot at Mix 127 hears the two chips as one (a fully wet distortion is mono). The chips'
thump stays in the centre.

## UI sounds

**SOUNDS** in SETTINGS (OFF by default, restored with the settings) turns
on short sounds on chip B's spare voice: a blip as the menu's cursor moves, a confirm as
ALGORITHM changes a value or opens a view, a chime with a toast, a buzz when an action is
refused (the cursor already at the menu's end, an action turned counter-clockwise), and a
drive "chunk" when SAVE saves. They never take a voice the keys use: with the keys
on chip A they play on chip B; with the keys on chip B (during a song) only on a voice whose
note has finished its release, and a note that needs that voice takes it back at once, ending
the sound. Off, they write nothing and chip B stays out of use.

## Panel

| Control (id) | Does |
|---|---|
| Note keys (14..40) | play F3..G5 at the current octave, at velocity 127: they sound as velocity off does, whatever the preset's velocity target |
| OCT- / OCT+ (buttons 0, 1) | octave -1 / +1 (-3..+3); their LEDs show the direction |
| **ENV / LFO / FX (buttons 4, 5, 2)**, on LIVE | open [LAB](#lab) at its ENVELOPE, MOD and FX page (in LAB they step to those pages; STEP takes them with a step held; FX on a song view, or on LIVE while a song plays, opens [PUNCH](#punch); in the other views they do nothing). FX is lit while the 8580 plays; the chip model is ALGORITHM on TONE (below) or CC 25 |
| K1 (encoder 2) | cutoff: 64 detents from a semitone above the chip's lowest cutoff to its highest, even in pitch (on the CHIP view: its focused section's first value, [below](#chip)) |
| K2 (encoder 3) | resonance (CHIP: the second) |
| K3 (encoder 4) | **the sound's own control**: RATIO on a sync sound (SYNC LEAD: the sync ratio, -12..+12 semitones from the preset's, a semitone a detent; the panel's alone, with no CC), PULSE on a sound with the pulse waveform (PWM BASS: the pulse width, 31 positions from 3 % to 50 %, 1.6 % a detent, clockwise wider; its modulation sweeps around that width, shallower near 3 % so it never goes thinner than 3 %), DECAY on the others (SAW LEAD, NOISE PERC: 0-15) (CHIP: the third) |
| K4 (encoder 5) | the release, 0-15 (CHIP: the fourth) |
| **PRESETS (encoder 6)** | the preset: clockwise the next (DICE after NOISE PERC, then the USER sounds [LAB kept](#lab), the empty slots skipped), clamped at both ends; with EDIT held it puts the current preset back to its factory settings (a USER sound, to the sound as kept); notes held on the keys or over MIDI play again on the new sound, with a fresh attack; in every view but where the view takes the encoder: TRACKER with REC on, STEP and INSTR always (the lane's or the song's instrument), ORDER with EDIT held (inserts or deletes an entry), TABLE's ARP helper (the waveform) |
| MASTER (pot) | volume: a digital gain on the final output, for everything that plays (the keys, a song on either chip, UI sounds), on an audio taper from -60 dB to full in even steps of dB, shown in percent of the pot's travel |
| **EDIT (button 6) held** + K1 / K2 / K3 / K4 | the selected effect slot's **Amount / A / B / Mix** (32 detents end to end, along each control's [curve](#knob-curves)), in every view but TRACKER with REC on, STEP with a step held or on its GROOVE page, and K1 and K2 on ORDER, INSTR and TABLE (the view's own, [below](#song-views)); K1-K4 are the knobs above again once EDIT is let go. EDIT is lit while the selected slot has an algorithm |
| **SCL (button 3)** | selects the next effect slot: Distortion, Modulation, FX; a large popup names the slot and its effect (`MOD SLOT`, `CHORUS`) on every view that does not show it |
| **HOME (button 8)** | acts when it is let go: the menu, from LIVE; back one view from any other (the menu, SETTINGS, CHIP, the song views, the status screen, SCENE, the glyph sheet, About); from the menu back to LIVE (a wipe). **Held 600 ms** it opens the [help card](#help) of the view that shows instead, and letting go then does nothing; a toast raised meanwhile waits and shows once the card closes |
| **SAVE (button 9)** | clean press and release: on every list its **OK**, opening or choosing the highlighted item: the menu's item (nothing on a value item; on SETTINGS it only asks, then does, STORE's format or RESET), [SONG](#song)'s action, the file LOAD or DELETE lists, a confirmation's yes (SAVE AGAIN; HOME is the no); save a USER profile on CHIP's chip focus, the song in a song view, settings elsewhere; hold and turn K1..K4: MIDI learn for that knob ([SAVE](#save)) |
| **SEQ (button 11)** | opens the song views, and steps through them ([below](#song-views)) |
| **PLAY (button 12)** | plays the loaded song from the song views' position, and stops it (each voice's release rings on); with EDIT held, goes on from where it stopped; lit while it plays. While it plays the keys play chip B (KEYS AUTO), or take voices from the song on chip A (KEYS A). A song the device cannot play is refused with a toast (`SNG: MULTISPEED 8 (MAX 4)`) |
| **REC (button 13)** | record mode on and off (outside the song views a toast says **REC ON** or **REC OFF**); in LAB it [sends the sound to the song](#send-a-lab-sound-to-the-song) instead, and in NOW PLAYING it lifts the soloed voice ([Lift a sound](#lift-a-sound)) |
| **GLO (button 7) held** + note key 1..3 / 4..6 | mutes voice 1..3 / solos voice 1..3 of the song (again: back), in every view; those six keys sound nothing while GLO is held; **the other keys play** (a change from before: held and latched are one rule) |
| **GLO tapped twice** (within 400 ms) | **latches** GLO's layer: the keys are the mutes and solos without holding GLO (a toast says `GLO LATCHED`, GLO's LED is lit, and LIVE shows the layer); a tap on GLO ends it (`GLO OFF`) |
| **SELECT (encoder 0)**, in the menu or SETTINGS | moves the selection (a line in reverse video) up and down the items; the list scrolls with it |
| **SAVE**, in the menu | the menu's **OK**: opens the item under the selection: CHIP the CHIP view, TRACKER the song views, SCENE the generative pieces, SONG the [song-file actions](#song), SETTINGS the settings page, STATUS the status screen, MIDI the MIDI page, CHARSET the glyph sheet, ABOUT the credits. On PRE or OCTAVE it does nothing (and saves nothing: the settings save themselves) |
| **ALGORITHM (encoder 1)**, in the menu | changes the item under the selection, which the [popup](#value-popup) also says in full: PRESET (PRE in the menu), OCTAVE; turned clockwise on a view's item opens it, as SAVE does |
| **ALGORITHM (encoder 1)**, in SETTINGS | changes the item under the selection, which the popup also says in full: KEYS, SOUNDS, TRACKER ROWS (ROWS), STORE (its state; SAVE [asks to format](#settings-and-store)), THEME, REC QUANTISE (REC), [SPREAD](#spread); on RESET it changes nothing (SAVE [asks](#settings-and-store)) |
| **ARP (button 10)**, on LIVE | the [chord arpeggio](#chord-arpeggio) on or off, when ARP is let go; **held**, K1..K3 turn its rate, order and span instead (the knob row shows ARP's page), and the release then switches nothing |
| **SELECT (encoder 0)**, on LIVE | pages the knob row: TONE, DIST, MOD, FX; on a slot's page K1-K4 turn that slot's Amount, A, B and Mix and SCL moves the page with the slot; it stops at either end |
| **ALGORITHM (encoder 1)**, on LIVE | steps the chip's profile on TONE (R2, R3, R4AR, R5, WORN; the 6581s and the 8580 R5 among them, so it is the chip model too; it stops at either end; the band's profile word shows the change), or the selected slot's algorithm on a slot's page or with EDIT held (counter-clockwise down to OFF, which turns the slot off; it starts from a musical setting, so it is heard at once: [Effect slots](#effect-slots)) |
| **SELECT (encoder 0)**, on CHIP | moves the focus: A/B tabs, CHIP (the profile and the character), DIST, MOD, FX, EXPERT; it stops at either end |
| **ALGORITHM (encoder 1)**, on CHIP | steps the focused section's choice: the profile on CHIP, the algorithm on a slot, or the four-control page on EXPERT; EDIT held on CHIP or EXPERT selects the USER save target |
| **SELECT (encoder 0)**, in TRACKER | moves the cursor one row, or one 8-row page with EDIT held; stops at the first and last body rows |
| **ALGORITHM (encoder 1)**, in TRACKER | the shown voice: voice 1, 2, 3 and round; the cursor's voice and the audition always match the voice on screen |
| **SELECT (encoder 0)**, in SCENE | the next piece clockwise, the one before counter-clockwise (DEMO, FIRE, PLASMA, SCOPE, RED MOON RITE, and round; SCENE opens on DEMO the first time, then on the piece it was left on): it wipes in, and a toast names it. SCOPE draws the voices of the chip the keys play as three triggered traces, green for chip A and amber for chip B; DEMO is SIDOU's logo between drifting starfields, its glow in the colours played; RED MOON RITE's duel follows a song with SIDOU's drum kit by its beats and anything else by its notes (a note on chip A is the left fighter's attack, on chip B the right's; a second note soon after the other's parry, its spark and shake by velocity; a chord flares the torches; high notes chop overhead, low notes sweep low; a held note sets the pair circling; a fast run is a flurry, a long run the spinning attack and the disarm) |

LFO, ARP and PRESETS (encoder 6) edit TRACKER with REC on (below), and STEP (ARP is the lane's gate,
LFO clears a held step, PRESETS the lane's instrument) and ORDER (ARP sets the restart) use them too;
on LIVE, ARP is the [chord arpeggio](#chord-arpeggio) and LFO opens LAB (with ENV and FX); elsewhere
LFO and ARP do nothing yet, nor do ENV and FX outside LIVE, LAB and the song views, and
PRESETS steps the preset. SELECT does nothing on ABOUT (on STATUS it turns the
[page](#status-pages)), ALGORITHM nothing on ABOUT and on STATUS but its CORES page.

## The button LEDs

Lit is active now; dim, a glow about a thirtieth as bright (the hardware's own), is set or
available. A key that is held lights, as always.

| LED | What it shows |
|---|---|
| OCT- / OCT+ | lit while the octave is below / above 0 |
| FX | lit while the 8580 plays |
| EDIT | lit while the selected effect slot has an algorithm |
| **ARP** | dim while the [chord arpeggio](#chord-arpeggio) is on; lit for the first half of each step. At 1 and 2 frames a step it flashes once a cycle instead (faster would read as flicker) |
| **PLAY** | dark stopped; while the song plays, dim, and lit for the first quarter of each beat |
| **REC** | dim while record mode is on; blinking through the count-in; lit while recording |
| GLO | lit while its layer is latched |
| **SAVE** | blinks while a question waits for SAVE to confirm (MIDI learn's clear-all, the song menu's confirmation, SETTINGS' armed STORE format) |

With GLO held or latched, the note keys 1-6 show the voices: keys 1-3 are lit while their voice
sounds and dark while it is muted, keys 4-6 blink for a soloed voice and are dim otherwise.

In [STEP](#step) the 16 leftmost note keys show the page instead of what is held: a lit key is a
step with a note, a dim one an empty step (a short last page leaves the rest dark), and the key of
the step the song plays flicks, inverted for 50 ms, as the song reaches it. The keys above 16 light
as they are held.

Blinks run at about 2.8 Hz. The flash hold of an update or a store erase puts every LED out, as
before.

## Value popup

A change of a parameter **from the panel** opens a large overlay over the view on screen, in any
view: the parameter's name at 3 times the font (24-pixel characters, 8 to a row; 2 times, 12
to a row, for a name or value longer than 8 characters), its value as large, and for a
continuous value a bar. It opens 3 rows a frame, stays while the control keeps changing, goes
**1 s after the last change** (3 rows a frame), and the view under it is back as it was. What
opens it, and what it says (the text the views show, from one place, `popup_text` in
`app/views.c`):

| Control | Popup |
|---|---|
| K1 / K2 on LIVE's page (every view but LIVE and CHIP, which show the knob instead: below) | CUTOFF (in Hz as LIVE's FILTER frame says it, `11.4K`), RESO (0-15) |
| K3 on LIVE's page (the same views) | the sound's own control: DECAY (0-15), PULSE (a percent of the full width), or on a sync sound RATIO (`+3`, in semitones) |
| K4 on LIVE's page (the same views) | RELEASE (0-15) |
| PRESETS (encoder 6) | PRESET and the preset's name (no bar), in every view but LIVE (whose header says it) |
| K1-K4 on CHIP's EXPERT section | the named expert control in its units: percent, DAC ratio `R`, voice-DAC DC units `DC`, Hz, WEAK / MED / STRONG, or noise write-back tap count |
| EDIT held + K1-K4 on LIVE (either page), with the focus on CHIP's chip section, and on STATUS, the menu, SCENE and the song views where EDIT + the knob turns the slot | the selected slot's effect by name and the control in the algorithm's own word with its value (0-127), at 2x: `OVERDRIVE` over `DRIVE 91`, `CHORUS` over `RATE 40`, and a bar; a slot that is off says `DIST OFF` over `AMT 40` |
| MASTER | VOLUME (0-100%, the bar the pot's travel), in every view, once the pot turns by about 1.5 % of its travel (a pot at rest never shows it) |
| ALGORITHM + EDIT on CHIP | the USER slot to save to (`SAVE TO`, `USER 2 -`) |
| ALGORITHM in the menu or SETTINGS, on an item with a value | the item in full and its value: `PRESET`, `OCTAVE`; in SETTINGS `KEYS`, `SOUNDS`, `TRACKER ROWS`, `STORE`, `THEME` (`HI-CONTRAST` or `C64`), `REC QUANTISE`, `SPREAD` (`OFF`, `10%` .. `100%`); SAVE on STORE or RESET brings it up too, asking: `WIPE STORE?` or `RESET ALL?` over `SAVE AGAIN` |

**LIVE and CHIP show a turned knob where it is instead of opening the popup over it** (the popup
would hide the very controls and meters being tuned): the knob's label (on LIVE, in row 15; on
CHIP, its label under the choice) is shown in reverse video, in the knob's own colour, for a
second after its last detent. EDIT held is the exception on LIVE: the effect slot's controls
are small on the knob row, so EDIT + K1-K4 opens the popup with the effect's name. The profile word and the selected slot's algorithm on LIVE do the
same when ALGORITHM changes them, and on CHIP the choice at 3x is the display of ALGORITHM. A
control the slot does not use stays dim. With ARP held the knob row is the arpeggio's, EDIT held
or not, and lights the same way. MASTER keeps its popup everywhere. STATUS, the menu and
SCENE keep every popup. On ORDER, INSTR and TABLE, K1 and K2 belong to the page: where they
change nothing (ORDER's subtune selector, K2 on the restart marker) they open no popup either.
Every turn that opens none is listed, with where the value shows instead, in one table
(`NO_POPUP`, [design notes](../design-notes.md#ergonomics)).

SELECT never opens it (it moves a cursor or a focus, which the screen shows); the buttons
OCT- and OCT+ say what they changed in a toast, as before, and SCL, which changes the selected
effect slot, in the popup (the slot's name and its effect: `MOD SLOT`, `CHORUS`), and a control's popup
replaces its toast; **a toast closes a popup that is open** (the two would stack over the same
rows). LIVE does not toast the selected slot or a slot's algorithm: its bottom band shows both
at 2x. Nothing opens under the boot or MIDI learn's frame (a knob there
does what it did), and a view change takes an open popup away at once. **MIDI never opens
it**: a controller sweep or a song would flood the screen. That is one switch,
`VIEWS_POPUP_MIDI` in `app/views.h` (0), or `views_popup_midi` at run time: on, a change of the
cutoff, resonance, pulse width or volume that no panel control made opens it as well.

**Toasts** use the large text too: 2 times the font on the two rows above the border, up to 13
characters; longer ones break at a space into two lines (up to 26 characters), and one whose
words fit neither (`SNG: MULTISPEED 8 (MAX 4)`) shows in the font's own size on one row.

## Song views

The song views make and play a song (M2d): **STEP**, **TRACKER**, **ORDER**, **INSTR** and
**TABLE**, all on the same GoatTracker 2 song (`app/song_view.h`), the one the [SONG](#song)
menu loaded (the last song at power-on). Make a song with the keys on STEP, with the cursor and
the keys on TRACKER, or by recording it ([below](#recording-while-the-song-plays)); a song made
here opens in GoatTracker. TRACKER (`app/tracker_view.h`; docs/art/README.md "TRACKER" shows it)
is the patterns in GoatTracker's layout, **one voice at a time at 2× the font** (12 rows) with the other two as activity strips on
the right, and the shown voice's orderlist and the bar row's command. **SELECT moves the row;
ALGORITHM steps the voice shown** (the cursor's voice: the note keys audition on it, below).
Its rows follow the song while it plays (with REC on too: what is recorded is seen landing),
the cursor while it is stopped; with REC on and the song stopped the edit cursor shows. The moving bar over still rows (the
**TRACKER ROWS** in SETTINGS: BAR, the default) or scrolling under a still bar (SCROLL, as
GoatTracker does). TRACKER ROWS is saved with the settings.

| Control | Does |
|---|---|
| **SEQ** | from any view, opens the song view used last over it (STEP the first time after power-on; HOME goes back to that view); in a song view, the next one: STEP, TRACKER, ORDER, INSTR, TABLE and round. The menu's TRACKER opens TRACKER. Not over [ABOUT](#song)'s tune, and not while a song loads (a LOAD, NEW, or the song coming back after a tune: `LOADING`: the press is kept and the view opens once the song is in, unless you press another button or open another view first) |
| **PLAY** | in every view: plays the song from the orderlist entry the song views show (the cursor's), or stops it (releases ring on). While it starts (the keys moving off chip A, [which chip the keys play](#which-chip-the-keys-play)) it shows as playing; PLAY again stops it |
| **EDIT held + PLAY** | goes on from where the song stopped (from the cursor if it never played) |
| **PLAY**, **EDIT held + PLAY**, a `.sid` tune loaded | the tune's: see [SIDS and NOW PLAYING](#sids-and-now-playing). The song views do not open while it plays (`SID PLAYING: STOP TO EDIT`); one that showed when the tune took the song's memory says **SID PLAYING / STOP TO EDIT** and takes no edits. With the tune stopped, SEQ or the menu's TRACKER gives it up for the song (`LOADING`: press again once it is back) |
| **REC** | record mode on and off: REC in red on the song views' top line. In TRACKER with the song stopped it enables note entry ([Editing TRACKER](#editing-tracker)); with the song playing, the keys and K1 and K2 are recorded ([below](#recording-while-the-song-plays)). STEP needs no REC to edit; REC there records |
| **SELECT**, in TRACKER | moves the row; with EDIT held, 8 rows (a page) |
| **ALGORITHM**, in TRACKER | steps the voice shown, V1, V2, V3 and round; with EDIT held, the edit step (below) |
| **HOME held** | the help card of the song view shown, in its state (a step held, REC on: [Help](#help)) |
| **GLO held + note key 1, 2, 3** | mutes voice 1, 2, 3 of the song, or lets it sound again |
| **GLO held + note key 4, 5, 6** | solos voice 1, 2, 3, or unsolos it: while any voice is soloed the soloed ones sound and the rest are silent; with none, the muted ones are silent |
| **Note keys**, in a song view | audition the song's current instrument on the cursor's voice through the player, on chip A with the song's setup, at the panel's octave, one note at a time (the last key wins). With the song stopped, PRESETS to another instrument plays the held key again on it (keys 17-27 on STEP). With the song stopped the audition takes chip A for the song (the keys elsewhere move to chip B, as for PLAY; the first note sounds a few tens of milliseconds late) and gives it back two seconds after the last note is let go; no row of the song plays |
| **SAVE** | a clean release saves the song; an unnamed song opens SAVE AS. Held + K1..K4 opens MIDI learn |
| **FX** | opens [PUNCH](#punch) over the song view (and over LIVE while a song plays; stopped, LIVE's FX opens LAB), the song playing on (STEP with a step held keeps FX for the step's SLIDE) |

GLO's layer works in every view and comes before the panel: one of the leftmost six keys
pressed while GLO is held (or latched) sounds nothing until it is let go, even if GLO is let go
first; the other keys play, and a key already sounding when GLO goes down sounds on. The mutes
and solos show in TRACKER's header (the shown voice's number grey, with MUT in red or SOL in white
beside its pattern) and on the other two voices' strips (grey, short while silent). **LIVE shows
them too**, and the song: its top line keeps the preset's name and, while a song plays, a **play
mark** at 2× that beats (yellow for the first 120 ms of a bar, white for a beat, grey between); row 20
says the tempo (`125 BPM`) and the voices' **badges** `1 2 3` (dark grey while a voice is silent,
reversed yellow while it is soloed), shown while a song plays or a voice is muted or soloed; and
while GLO's layer is on (held or latched) the bottom band becomes the layer: `GLO  MUTE SOLO` (or
`GLO LATCHED`) and six boxes at 2×, **M1 M2 M3 S1 S2 S3**, red when a mute is on and yellow when a
solo is. **STEP, TRACKER and ORDER show the same boxes** at their foot while GLO's layer is on
(rows 27-28 on STEP, replacing the second row of pads; rows 28-29 on TRACKER and ORDER, replacing
the foot's lines, the position included), drawn by the same code; they go when GLO does.

TRACKER's header (rows 0-1): the shown voice **V1** at 2× in its colour (light red, cyan, light
green), its pattern **PAT 03** at 2× (hex; **NEXT 05** in yellow while ORDER has an entry
[queued](#the-next-entry-queued-on-the-bar), and STEP's header the same), a play mark or a stop square, the tempo in BPM small (the
frame rate times the play routine's calls a frame, over the calls a row and the rows a beat, 4;
funktempo's two speeds averaged: tempo 6 on PAL is 125.3 BPM, shown 125), under it the song's
[swing](#the-groove-page) (`BPM` while straight) and REC in red. Row 2
numbers the strips. The rows: 12 pattern rows of two cell rows, each its number small (yellow on
the current row), the note at 2× and the instrument at 2× in the voice's colour, the command
small, **except on the current row, where it is 2× too** (when it has one: the dark grey bar
grows three columns to hold it); the current row a dark grey bar. At the foot: the orderlist from
the shown voice's entry, the current row's first command spelled out, and **ORD 03 ROW 1A** (hex:
the player's while the song plays, the cursor's while it is stopped). The other two voices are the **strips** on the
right: a tall bar where a note sounds on that row of that voice's own pattern, a short one where
none does, in the voice's colour (dark grey while the song mutes it).

### STEP

STEP (`app/step_view.h`; docs/art/README.md "STEP" shows it) is the song made like a drum
machine: **the 16 leftmost note keys are steps 1-16** of the selected voice's pattern, and a
**held step plus a knob is a parameter lock**. It edits the same pattern TRACKER shows, so a
song made here opens in GoatTracker. The voice is the song views' voice (the lane marked by the
arrow); a page is 16 rows of its pattern (the pattern's length says how many pages: 64 rows,
4 pages), and one more page after the last, **GROOVE** ([below](#the-groove-page)). It needs no
REC. The pads under the lanes are the
16 keys in beats of four, numbered by beat (1 2 3 4, four times; the second and fourth beats
shaded, each beat's first number brighter); a held step's number in the pattern shows in the
HELD STEP frame (`HELD STEP 22`).

| Control | Does |
|---|---|
| Step key 1-16, pressed and let go | toggles a note at that step on the selected lane: the lane's note (C-3 until PRESETS with a step held changes it) and instrument; off writes a rest. The key also auditions the step's note, as TRACKER's keys do, with the step's cutoff, resonance, filter mode, route and pulse LOCKs, its waveform SET and, with the song stopped, its ACCENT (its chance does not apply to an audition; its character LOCKs are the row's, heard when the song plays it). A key held with a knob turned on it is a lock (below) and toggles nothing; the turn is heard at once on the held note, and the locks go when the key is let go |
| SELECT | selects the lane, V1, V2, V3 and round |
| ALGORITHM | pages through the pattern (the header's `PAGE 1 2 3 4 G`, the page shown reversed); past the last page, the [GROOVE page](#the-groove-page). While the song plays the page follows the playing step, and a clockwise turn opens GROOVE |
| PRESETS | the lane's instrument, 01-3F, its name in the popup (`03 KICK`: a NEW song's drum kit, [SONG](#song)); with a step held, that step's note (and the lane's note for the steps toggled after it), played again on each new note while the song is stopped |
| ARP | the lane's gate: **STACCATO** (the default) or **LEGATO**, shown under the lane as `STAC` or `LEG`. It switches when ARP is let go, or as soon as another control is used while it is down: EDIT pressed while it is down is MUTATE instead |
| Step held + K1 | cutoff **LOCK** on that step: 32 of 2047 a detent, from the middle (1024) |
| Step held + K2 | resonance LOCK, 0-15 |
| Step held + K3 | pulse width LOCK, 64 of 4095 a detent from the middle (2048) |
| Step held + K4 | waveform **SET**: OFF, TRI, SAW, PULSE, NOISE; the held step plays again with each while the song is stopped. As in the song, an instrument whose wave program sets its own waveform takes over after the first frame |
| Step held + EDIT + K1-K4 | the character's LOCKs: age/heat, DAC, thump, bleed (0-127) |
| Step held + ALGORITHM (EDIT or not) | the step's **chance** to play on each pass, 100 % (always) down to 0 in steps of 5; the popup says `CHANCE 75%`, the frame the number beside the note, the notch is yellow (it is a lock) |
| Step held + FX | **SLIDE** on that step, on and off (toast `SLIDE ON`, `SLIDE OFF`; a lock: the yellow notch): the note's gate is held through the rows up to the next note, GoatTracker's hard restart skipped, and the next note glides from this pitch over 4 frames, as a 303's slide |
| Step held + ENV | **ACCENT** on that step, on and off (`ACCENT ON`, `ACCENT OFF`): for its row the cutoff is 384 higher, the resonance 4 higher (each clamped) and the voice's sustain full; the held step plays again with it and without it while the song is stopped |
| Step held + LFO | clears that step's locks, its chance, its SET, its slide, its accent and its ratchet |
| ENV (no step held, on a pattern page) | **COPY** the shown lane's 16 steps of this page (a last page shorter than 16 copies the steps it has): the toast says `COPIED 16 STEPS`. A step is its row (note, instrument, command and data, so a ratchet, which is the row's instrument, and a SET, which is the row's `7XY`, come along) and every LOCK on it (chance, slide and accent too). The clipboard holds one copy, kept until power-off, in a lane of any pattern and of any song; a page whose locks do not fit it (64) is refused, `TOO MANY LOCKS`, not cut |
| LFO (no step held, on a pattern page) | **PASTE** the copy onto the shown lane's shown page (rows and locks; a page cut off by a shorter pattern pastes the steps that exist: `PASTED 8 STEPS`). Nothing copied: `NOTHING COPIED`. The rows go in one a frame like any STEP edit; leaving STEP before the toast lets the paste finish |
| EDIT + ARP | **MUTATE**: two small changes to the lane's pattern, a note nudged to the next note of the scale or taken away, or a ghost step of the scale added; toast `MUTATED`. Either finger may land first (ARP first leaves the lane's gate as it was) |
| EDIT + SCL | **DICE**: a new pattern for the lane, notes of the scale on a rhythm grid; toast `NEW PATTERN`. The roll is made when SCL is let go, unless a knob was turned (or another button pressed) while it was held. It is the same chord whichever lands first: SCL alone on STEP waits for EDIT, and selects the next effect slot (as everywhere) when it is let go, or as soon as another control is used while it is down |
| EDIT + SCL held + K1 | DICE's **density**: `SPARSE`, `LIGHT`, `MEDIUM` (the default, what DICE always rolled), `BUSY`, `FULL` (a note on every step); the frame shows it at 2x, the popup too |
| EDIT + SCL held + K2 | DICE's **range**: `1 OCT` (the lane's note and the scale above it), `2 OCT` (the default, what DICE always rolled: and the octave above), `3 OCT`, `BASS` (the lane's octave and the one below); MUTATE's ghost steps keep to it too. A drum lane ignores it (its range shows grey) |
| EDIT + SCL held + K3 | the selected lane's DICE **scale**: `MIN PENT` (the default), `MAJ PENT`, `MINOR`, `MAJOR`, `DORIAN`, `CHROMATIC`; MUTATE keeps to it too. Each lane has its own (a lane never set has V1's) |
| EDIT + SCL held + K4 | DICE's **rhythm**: `STRAIGHT` (the default, what DICE always rolled), `OFFBEAT`, `3-3-2`, `FOUR`, `BROKEN`; melodic and drum lanes alike |
| EDIT + SCL held + PRESETS | the selected lane's **role**: `AUTO` (the default), `DRUMS`, `BASS`, `BASS+DRUMS`, `ACID`, `ARP`, `LEAD`, `NONE`, a detent a step, stopping at the ends. The frame says it small beside the root (`PRE ROLE`), the popup large; it goes into the song's `SCNE` chunk ([song format](song-format.md)), the other lanes `AUTO` if the song had none. It steers DICE (below, **Roles**) and RED MOON RITE. A turn spoils the roll, as K1-K4's do, and the lane's instrument stays |
| EDIT + SCL held + a note key | the selected lane's **root**, the note DICE and MUTATE build on (a step key too: it toggles nothing then); the frame says `ROOT` and the note. The key sounds nothing and does not spoil the roll: letting SCL go still rolls, on the new root. Roots are not saved (C-3 when a song loads) |
| EDIT + ENV | **SWEEP**: a filter sweep on the lane's pattern, GoatTracker's `C` command (FILTER CUTOFF) every second row from the first, `10` to `F0` or `F0` to `10` (the seed picks; toast `SWEEP UP` or `SWEEP DOWN`). A row that has a command keeps it; the sweep writes only empty command cells, one row a turn, and undo steps back one cell. It moves the filter of every voice routed through it (the instrument's filter table or a LOCK), as in GoatTracker |
| EDIT + LFO | undoes the last cell edit, then redoes it (one step, as TRACKER's; the help card says E+LFO ONE UNDO); either finger may land first. Right after a paste it undoes the paste, rows and locks (once: there is no redo of a paste); any edit after the paste makes it the last cell edit again |
| Keys 17-27 | audition, as in the other song views |
| GLO + a step key | the mute or solo of the layer; no step toggles |

**Two kinds, one meaning each.** A **SET** is GoatTracker's own `7XY` command written into the
step's row (a row with a command already refuses it: `ROW HAS A COMMAND`): the player holds the
waveform from that row until the next waveform change, as GoatTracker plays it, and a song with
SETs plays in GoatTracker as it does here. It shows as `SET` in cyan, and on the step as a cyan
notch. A **LOCK** is SIDOU's: one parameter replaced for that row only (the `LOCK` chunk,
[song format](song-format.md#sidous-trailer)); the song's own value is back at the next row. It
shows as `LOCK` in yellow, and on the step as a yellow notch (both: the yellow one, and the
frame says both). A persistent cutoff change is TRACKER's `CXY` command.

**Chance, MUTATE and DICE (generative play).** A step with a chance below 100 plays that often
on each pass of the pattern: the roll is made as the row before it starts, from a seed PLAY takes
anew, and a step that loses it plays as a rest (its note is dropped; commands, timing and the
gate rows stay). The chance is a lock of the `LOCK` chunk (parameter 9), so it moves with its row
under row inserts and deletes, undo restores it, and GoatTracker plays the step always. MUTATE and
DICE write ordinary cells through the editor, one row a turn like every STEP edit, so the lane's
pattern stays plain GoatTracker data (undo steps back one cell at a time, as for any edit); both
need no step held and no REC (they do nothing while recording: REC on, the song playing and any count-in over), and they stop if STEP is left before they finish. The notes are the
**minor pentatonic** (or the lane's DICE scale, below) on the lane's note, its root (the one PRESETS sets with a step held, or a note key with EDIT + SCL held; C-3 by default), over
DICE's range (the octave above too, by default); a lane the SCNE chunk calls DRUMS keeps its one note and varies only where it
hits. DICE puts hits on the eighths for a melodic lane (the beat 85 %, the offbeat 55 %) and on the
sixteenths for a drum lane (90, 15, 50, 25 % through the beat), a key off after each hit on a
staccato lane; a row's command and data stay. The seed comes from the time of the press, so each
press is another pattern.

**DICE's settings** (the `DICE` chunk, saved with the song): while EDIT + SCL is held, the HELD STEP
frame and the pads give way to ` DICE - LET GO TO ROLL ` with the four settings at 2x, each beside
its knob, K1 `DENS`, K2 `RANGE`, K3 `SCALE` (the selected lane's) and K4 `RHYTHM`, and under them
the lane's `ROOT` (its note, `C-3` by default; a note key sets it). On a drum lane RANGE and SCALE
are grey: it keeps its one note. Beside the root, `PRE ROLE` and the lane's role (PRESETS turns it).
TRACKER shows the same frame and takes the same knobs. With `STRAIGHT` the
density picks the grid's chances (melodic lane, percent by place in the beat 1-2-3-4: SPARSE 60 0 0
0, LIGHT 85 0 25 0, MEDIUM 85 0 55 0, BUSY 90 35 75 35, FULL 100 each; a drum lane SPARSE 80 0 15 0,
LIGHT 90 5 30 10, MEDIUM 90 15 50 25, BUSY 95 40 75 55, FULL 100 each). The scale is semitones above the
lane's note: minor pentatonic 0 3 5 7 10, major pentatonic 0 2 4 7 9, minor 0 2 3 5 7 8 10, major 0 2
4 5 7 9 11, dorian 0 2 3 5 7 9 10, chromatic all twelve. The other rhythms weigh each place of two
beats of sixteenths (percent at MEDIUM, places 1-8): OFFBEAT 10 0 90 0 10 0 90 20, 3-3-2 95 0 0 85 0
0 85 0, FOUR 100 0 20 0 100 0 20 0, BROKEN 90 0 30 65 0 45 75 20; the density scales the weights
(SPARSE half of each, LIGHT three quarters, BUSY each plus 20, FULL 100 everywhere). The range picks
the octave of each note: the lane's own (1 OCT), it or the next (2 OCT), one of three (3 OCT), or it
or the one below (BASS, never below C-0). A song with no chunk is MEDIUM, the minor pentatonic,
STRAIGHT and 2 OCT.

**Roles** (EDIT + SCL held + PRESETS; the `SCNE` chunk). A **DRUMS** lane keeps its one note, as
above. An **ARP** lane rolls **chords** (toast `NEW CHORDS`): each hit is a note, the lane's
instrument and GoatTracker's `8XX` (WAVETABLE POINTER) at one of four shared chord programs in the
song's wavetable: **MAJ** (0 4 7), **MIN** (0 3 7), **SUS4** (0 5 7) and **7** (0 4 7 10), rows `00`
and the semitones over the note, a frame each, and a jump back to the first. Their left byte `00`
keeps the waveform, so one program serves every instrument: the chord plays the instrument's
first-frame waveform (a NEW song's PULSE and BASS have pulse; an instrument whose first frame is
the test bit, `09`, is silent in a chord). The chord is one whose tones are all in the lane's scale
on its root, the seed's pick among those that fit the hit's note (the next note of the scale up
when none does). The first ARP roll writes the four programs after the wavetable's last row, 17
rows through the batch writer, then the cells; later rolls find them by their rows, wherever they
are. With no room the roll says `TABLE FULL` and writes nothing. A hit's command is its chord's; a
row without a hit loses an `8XX` an earlier roll left there. TRACKER's command line names the chord
of the cursor's row (`V1 8 07 CHORD A MIN`). An **ACID** lane rolls as a melodic lane and puts
[SLIDE and ACCENT](#step) locks on its notes, as a 303 line: a SLIDE on a note the next row's note
follows, three times in ten, an ACCENT on a note, about a third of them; a row the roll leaves
without a note loses both. A **BASS+DRUMS** lane is one voice time-shared
between the drums and a bass: the NEW song's **KICK** and **SNARE** (instruments 03 and 04, found
by their bytes; a song without them says `NO DRUM KIT`) on the rhythm's strong rows of each bar of
16 rows, four a beat (`STRAIGHT` and `OFFBEAT` a kick on beats 1 and 3, the snare on 2 and 4;
`3-3-2` kicks on rows `00 03 08 0B`, the snare on `06 0E`; `FOUR` a kick on every beat; `BROKEN`
kicks on `00 07 0A`, the snare on `04 0C`; TRACKER's row numbers within the bar), and between them the lane's instrument as the bass, notes
of the scale in the range at the density (`BASS` range suits it). A strong row's instrument is a
**drum over the bass**: three frames of the kick or the snare, then the bass's own wave program on
the row's note, the root for a kick and a note of the scale for a snare. In a staccato lane its key
off comes a row later than a note's, so the bass is heard. The first roll writes the two
instruments, named `KICK+` and `SNR+` and the bass's name, and eight wavetable rows; later rolls
find them, and another bass gets its own two. They copy the bass's envelope, pulse and filter as it
is then, and share its wave program: change the bass's envelope, pulse or filter and the next roll
writes a new pair. When the song has no room for them (two instruments, eight wavetable rows), or
the bass's wave program does not start with a gated waveform and a note, the roll says `PLAIN KIT`
and puts the KICK and SNARE themselves there, on the lane's root, as SIDOU did up to 2.2. `BASS`, `LEAD`, `NONE` and `AUTO` roll as before; MUTATE leaves a chord's
command as it is.

**Gate.** A staccato lane writes a key off on the next row if that row has no note, and takes
it away with the note; where the row before a removed note holds a note, the removed note's row
becomes that note's key off. A legato lane writes nothing but the note. Both are real key-off
rows, so GoatTracker plays them the same.

The edits go to the player one at a time between its blocks; the first key after a pause starts
the audition, which holds edits for a short time. Taps and knob turns in that time wait in order
(at most four besides the one being written; a fifth is refused with `WAITING`). Refusals use
the large toast (`SAVING`, `SONG FULL`, `INVALID EDIT`, `NO SONG`, `LOCKS FULL`).

#### The GROOVE page

The page after the pattern's last (`G` on the header's PAGE row; ALGORITHM's popup says `PAGE`
over `GROOVE`) holds the song's and the lane's groove, **each control with one meaning and no
held keys**. The header and the lanes stay; the frame below is **GROOVE** with the lane and the
picked step (`GROOVE  V1 STEP 5`) and the four values, each a knob's name, a bar and the value:
`K1 SWING STRT`, `K2 HITS 4`, `K3 ROTATE 0`, `K4 RATCHET OFF`; the pads light the picked step.
Every turn opens the big popup.

| Control | Does |
|---|---|
| K1 | the song's **SWING**, a detent a level: `STRAIGHT`, `LIGHT`, `SHUFFLE`, `HARD` (below, **Swing**); the header says it under the BPM |
| K2 | the selected lane's **HITS**, 0 to the lane's length: that many hits spread as evenly as the steps allow (Bjorklund's rhythm: 3 of 8 is `x..x..x.`), written as the lane's steps (below, **Euclid**). The popup says `HITS` over `3/8` |
| K3 | the lane's **ROTATE**: the rhythm a step later a detent, round the lane (`ROTATE` over `1`) |
| K4 | the picked step's **RATCHET**: `OFF`, `x2`, `x3`, `x4`, the step played that many times in its row (below, **Ratchets**); the step shows that many short yellow ticks under it on the pattern's pages. A count the song's rows are too short for is refused in the popup (`NO x4`), a rest says `NO NOTE` |
| Step key 1-16 | **picks** that step for K4, on the page the lanes show; it toggles nothing and sounds nothing, so tapping round the steps leaves the pattern as it is |
| PRESETS | moves the picked step through the whole lane (`STEP` over `22/64`), the lanes following its page |
| ALGORITHM | counter-clockwise, back to the pattern's pages, on the picked step's page; clockwise it stays |
| SELECT | the lane, as on the other pages; HITS and ROTATE are the new lane's |

K1-K4 are the page's with EDIT held too (the effect slot's shortcut is on the other pages). The
page opens on the page it was reached from (the playing one while the song plays, the picked step
keeping its place in the 16), and STEP opens on the pattern's pages again (SEQ, HOME). EDIT +
SCL's DICE, EDIT + ARP's MUTATE, EDIT + ENV's SWEEP, EDIT + LFO's undo, ARP's gate, REC, SEQ and
SAVE work as on the other pages; the page's help card is **GROOVE**.

**Ratchets** (K4). A ratcheted step plays a **copy of its instrument**
whose wave table gates the note off and on again, so the song stays GoatTracker data and plays
the same there. The copy is the instrument's sound (envelope, pulse, filter and vibrato) with its
first frame the wave program's first waveform (the first hit), its gate cleared 1 frame before the
next note (its hard restart shortened, so the last hit sounds), and a wave program of the hits
before the last: a hold, a frame with the gate off and a frame with it on again, then a jump to the
instrument's own program, which the last hit plays. The hits are a row's frames over the count
apart (the shorter row of a swung pair): at speed 6, x2 is hits 3 frames apart and x3 2 apart;
x4 needs rows of 8 frames (speed 8, or a slower swing), since a hit is at least a frame on and one
off. Copies are **shared**: one for each instrument, count and row length, found by its bytes
and its program, so ratcheting more steps costs nothing more; each new one takes a free
instrument slot (named after the instrument, `KICK x3`) and up to 10 wave table rows after the
table's last. With no free slot the ratchet is refused (`INSTRUMENTS FULL`), with no room in the
table `TABLE FULL`. OFF, and LFO's clear, give the step its instrument back; a copy no step uses
stays in the song, ready for the next step ratcheted that way.

**Euclid** (K2, K3). A turn of HITS or ROTATE writes the selected lane's rhythm into its pattern
as ordinary steps, over the whole lane (its `STEPS`, up to 128): a step the rhythm hits and that
has no note gets the lane's note and instrument, a step it misses loses its note, each as a step
key's toggle does (the lane's gate writes its key offs), and a hit that already has a note keeps
it. So the lane's notes, its locks (they stay on their steps), SETs and slides apply, the song is
plain GoatTracker data, and the change is heard on the next pass. There is no EUCLID mode to turn
off: the steps are the lane's own from the moment they are written, and a step key, DICE or
MUTATE changes them as any others. HITS at 0 is the rhythm of no hits: the lane's notes go. HITS and ROTATE are each lane's, not saved (0 when a song
loads, as roots are), and a turn starts from the values the page shows. Bjorklund's rhythms start
on a hit: E(5,8) is `x.xx.xx.`, E(7,16) `x..x.x.x..x.x.x.`. DICE is unchanged.

**Swing** (K1) is the song's shuffle: the offbeats of what the song plays come late. A song that
plays eighths (its odd rows hold fewer than half as many notes as the rows halfway through each
beat, as SIDOU LOOP) swings its eighths: rows 0 and 1 of each beat play long, 2 and 3 short, so
the offbeat eighth comes 12, 14, 16 or 18 frames after the beat at speed 6. A song that plays
sixteenths swings them: each first row of a pair long, the second short. At speed 6 the levels
are rows of 6 and 6 frames, 7 and 5, 8 and 4, 9 and 3 (50, 58, 67 and 75 % of each pair); at
other speeds the same shares to the nearest frame, a level a speed cannot give (the same pair as
the level below, or a short row under 2 frames) refused in the popup (`NO LIGHT` at speed 3; the
song keeps the last level it could give). It is GoatTracker's **funktempo** (`EXY`), written
into voice 1's patterns (on every second row of a beat for eighths, every first row of a pair
for sixteenths, always on the first row of voice 1's first pattern), so the song swings the same
in GoatTracker and from wherever it starts; a turn is heard within about two beats while the song
plays, and STRAIGHT goes back as quickly. A row with another command keeps it (the rows around
it swing); a first row with another command refuses the swing (`ROW HAS A COMMAND`), and `FXX`
(SET TEMPO) there is replaced by the funktempo at its speed. The two speeds still add up to the
tempo's, so the BPM shown, their average, stays. The song views' header says the level under the
BPM, in yellow (`LITE`, `SHUF`, `HARD`; `BPM` while straight). STRAIGHT at speed 6 takes the
commands away. Each pair is a row of the speed table, found if the song has it and added after
the table's last row if not (the detents turned before the next frame make one level; the rows
of levels a slower turn passed through stay, unused). Per-pattern swing is TRACKER's own `E`
command (an `E` whose speeds add up to another tempo is kept).

### Generative play in TRACKER

TRACKER has STEP's MUTATE, DICE and SWEEP on the **shown voice's pattern** (the one at the cursor,
or the one playing), with the current instrument (PRESETS with REC on), as a staccato lane unless
STEP set that lane LEGATO. The same seed, pattern, settings and root roll the same pattern in
both views. They work with REC off and with REC on while the song is stopped, and do nothing while
REC records (the song playing).

| Control | Does |
|---|---|
| EDIT + ARP | **MUTATE** (toast `MUTATED`), either finger first; with REC on too, where ARP alone writes a key off: while the song is stopped it writes it when ARP is let go (or as soon as another control is used), so EDIT landing after ARP is MUTATE and no key off |
| EDIT + SCL | **DICE** (toast `NEW PATTERN`), rolled when SCL is let go unless a knob was turned or another button pressed; SCL first, then EDIT, is the same chord, and SCL alone selects the next effect slot when it is let go |
| EDIT + SCL held | the settings frame over the window's lower half (rows 15-26): K1 density, K2 range, K3 the shown voice's scale, K4 rhythm, PRESETS the voice's role, a note key the voice's root, as in [STEP](#step) |
| EDIT + ENV | **SWEEP**, as in STEP |
| EDIT + LFO | undoes one cell of the run, as for any edit |

DICE's roles work as in STEP: an ARP voice rolls chords (`NEW CHORDS`) and the command line
under the rows names the chord of the cursor's row (`V1 8 07 CHORD A MIN` in place of `WAVETABLE
POINTER`); a BASS+DRUMS voice rolls the kick and snare over the bass, with the current instrument as the bass.

A row whose step STEP gave a **chance** below 100 % shows a yellow `%` beside its number; the
chance itself is edited in STEP (a step held + ALGORITHM).

### Editing TRACKER

**REC on** enables pattern editing. The row number is a yellow block; the selected note or
instrument is reverse yellow at 2×. When editing a command or its data, the whole command/data
field expands to 2× in reverse yellow. Other voices remain activity strips.

| Control | With REC on |
|---|---|
| Note key | writes its note and the current instrument into the cursor's row, auditions it, then advances by the edit step (wrapping within the pattern) |
| ARP | writes key off (`===`), keeping the row's other fields, when it is let go (at once while REC records; EDIT + ARP is MUTATE, above) |
| LFO | clears the note to a rest; a second press on the same row clears all four fields. While the song is stopped the rest is written when LFO is let go (or as soon as another control is used), at once while REC records, so EDIT may land after LFO: EDIT + LFO is then the undo and no rest |
| EDIT + LFO | undoes the last edit; the next press redoes it (also available with REC off). Undo keeps **one step**: the help card says E+LFO ONE UNDO |
| K1 | instrument number, 00–3F (00 leaves the playing instrument unchanged) |
| K2 | command, 0–F |
| K3 / K4 | data's high / low nibble, independently clamped to 0–F |
| PRESETS | current instrument for note entry and audition, 01–3F, its name in the popup |
| EDIT + PRESETS | clockwise inserts an empty row and drops the tail; counter-clockwise removes this row and appends a rest; pattern length stays fixed and locks follow their rows |
| EDIT + ALGORITHM | edit step, 0–16; 0 stays on the same row |

K1–K4 show the instrument, command or data being set in the large value popup. Navigation and
the step/current-instrument selectors do not change the song. With REC off keys only audition
and K1–K4 keep their LIVE functions. An edit waits for the player's acknowledgement before it
can be undone. While arena compaction runs, further edits wait: **TIDYING**. Refusals use large
toasts: **SAVING**, **SONG FULL**, **INVALID EDIT**, or **WAITING** while another edit completes.
While a save runs the header says **SAVING** and edits are refused (see [SONG](#song)); an edit
that would take the song past 65,536 bytes saved says **SONG FULL**.

### The next entry, queued on the bar

On ORDER, while the song plays, **PLAY with the cursor on another entry queues it**: the entry
starts at the end of the current bar (4 × `ROWS/BEAT` on the [MIDI page](#the-midi-page), 16
rows by default, counted on the shown voice's pattern as LIVE's beat counts them) or at the end
of that pattern if it comes first. All three voices go to the entry, as ORDER's PLAY from it would start them,
on the exact call the bar ends on, so the beat does not slip; with an external MIDI clock the
clock keeps the time. ORDER marks the queued entry **NEXT** and STEP's and TRACKER's headers say
**NEXT 05** in yellow until it starts. A second PLAY on another entry replaces the queue; PLAY on
the queued entry or on the playing one stops the song, and a stop (MIDI STOP too) drops the
queue. Song edits wait (`WAITING`) while an entry is queued, and go in once it starts.

### ORDER, INSTR and TABLE

SEQ cycles **STEP → TRACKER → ORDER → INSTR → TABLE → STEP**.
These pages share TRACKER's high-contrast, 2× values and bounded redraws. They edit the same
song through the player's queue; no separate instrument or table copy is edited. Values may
wait for acknowledgement. **SONG FULL**, **SAVING**, **SONG BUSY**, **TIDYING** and invalid-edit
refusals use the large toast. K1/K2 show the actual edited value in the value popup.

| Page | Control | Does |
|---|---|---|
| ORDER | SELECT | moves between the subtune selector, entries and the restart marker; with EDIT held, 12 entries (a page) |
| ORDER | ALGORITHM | selects the subtune on its selector; elsewhere changes the shown voice |
| ORDER | K1 / K2 | changes the entry's value / kind (pattern, repeat, transpose) |
| ORDER | EDIT + PRESETS | clockwise inserts an entry; counter-clockwise deletes it |
| ORDER | ARP | sets the restart to the cursor's entry |
| ORDER | PLAY | plays from the selected subtune and cursor entry; while it plays, on another entry, **queues** that entry for the bar's end ([below](#the-next-entry-queued-on-the-bar)); on the playing entry or the queued one it stops |
| INSTR | PRESETS | selects instrument 01–3F; with the song stopped, a held key plays again on it |
| INSTR | SELECT | selects one of the nine parameters, then a character of its 16-byte GT2 name; with EDIT held, 8 (ATK/DEC to 1ST WAVE, then the same character on the name's other line) |
| INSTR | K1 / K2 | coarse (16) / fine (1) adjustment of the selected byte or name character |
| INSTR | EDIT + SEQ | on WAVE/PULSE/FILTER/VIBRATO pointer, opens that table at its pointer; otherwise asks SELECT A PTR |
| INSTR | ENV / LFO | [pulls the instrument into LAB](#pull-an-instrument-into-lab), which opens at ENVELOPE / MOD (`EMPTY INSTRUMENT` for one with no bytes: nothing happens); FX opens [PUNCH](#punch), as on every song view |
| TABLE | ALGORITHM | selects WAVE, PULSE, FILTER or SPEED |
| TABLE | SELECT | selects table row 01–FF; with EDIT held, 12 rows (a page) |
| TABLE | K1 / K2 | edits the left / right byte |
| TABLE | ARP | on the WAVE table: opens the [ARP helper](#arp-helper) on the arpeggio at the cursor row (a new one on a blank row; **NOT AN ARP** when the rows are anything else, **WAVE TABLE ONLY** elsewhere) |

ORDER shows one voice's decoded entries at 2×; the other two have compact raw-hex summaries.
While the song plays, the shown voice's playing entry has a play mark (▶) beside it.
Repeats use `R0` for 16 times; transpose `-10` means minus 16 semitones (hex), not minus zero.
Choosing an unheld pattern creates an empty 64-row pattern before publishing its reference;
the whole request is checked against the serialized-size cap first. Invalid repeat/transpose
sequences are refused without creating a pattern. Instrument names use GT2's 16 raw bytes;
untouched imported bytes are preserved, and name-only instruments follow GoatTracker's normal
save rules. TABLE's footer spells out the selected operation, including absolute/relative
wavetable notes and jumps (SPEED's FF is a speed value, not a jump).

INSTR says what its WAVE, PULSE and FILTER pointers point to, so the program needs no trip to
TABLE: beside each pointer's hex, small, the program's first two words, and at the foot, at 2x,
the whole summary of the pointer under the cursor (up to 15 characters, the program's first 8
rows up to its jump). WAVE: the first waveform (`TRI`, `SAW`, `PUL`, `NOI`, combinations such
as `S+P`, `OFF` for an inaudible one) and the notes in order, relative in semitones (`+0 +4 +7`)
or absolute (`C-4`): `PUL +0 +4 +7`. PULSE: the first width set, as a percent, and `PWM` when
a slide follows: `50% PWM`. FILTER: the mode (`LP`, `BP`, `HP`, `LBP`, `NTCH`, `BHP`, `ALL`), the
first cutoff in hex and `SLIDE` when one follows: `LP 40 SLIDE`. A pointer of 00 shows nothing
beside it and `NO PROGRAM` at the foot. On ATK/DEC and SUS/REL the foot spells the envelope out in the SID's
times: `A 2MS D 1.5S` (attack 2 ms to 8 s, decay 6 ms to 24 s), `S 4 R 0.3S` (the sustain level
0-15, release 6 ms to 24 s).

### ARP helper

An arpeggio in GoatTracker's wavetable is relative note steps, a delay between them and a jump
back; entered by hand they are rows of raw bytes. TABLE's ARP helper writes those rows from a
list of semitone offsets, a speed and a loop step, and reads them back. The song stays plain
GoatTracker 2: the helper adds no engine and no chunk, only wavetable rows.

On the WAVE table put the cursor on the arpeggio's first row (from INSTR, EDIT + SEQ on the
WAVE PTR lands there) and press **ARP**. A blank row opens a new arpeggio (a major chord, 2 ticks
a step); rows the helper wrote, or hand-made ones of the same shape, open as that arpeggio;
anything else says **NOT AN ARP** and nothing changes. The page shows the number of steps, the
speed and the loop step at 2x, the offsets four to a line (the step the cursor is on in
reverse, the loop step in yellow), the waveform (`WAVE PULSE`) and where SAVE writes (`SAVE AT ROW 01`).
Under the name, `HEARING DRAFT`: while the helper is open the keys play the draft, not the rows in
the song.

| Control | Does |
|---|---|
| SELECT | the step under the cursor |
| ALGORITHM | the number of steps, 1-8 (a new step copies the last) |
| K1 / K2 | the step's offset over the played note: an octave / a semitone, -64 to +63 |
| K3 | the speed: ticks a step lasts, 1-16 |
| K4 | the loop step: where the arpeggio returns to after the last (1 loops all of it); **HOLD** plays the steps once and holds the last |
| PRESETS | the waveform the rows carry: TRI, SAW, PULSE, NOISE, TRI+SAW, TRI+PUL, SAW+PUL, ALL 3 (the gate stays; a hand-made row's sync or ring bit stays too, and a byte the list lacks shows as hex until PRESETS picks one) |
| SAVE | writes the rows and closes the helper (**ARP SAVED**); the keys play the draft until the rows are written, then the song's rows, which are now the same |
| HOME | closes it without writing; the keys play the song's own rows again |
| keys | play the draft: the current instrument on the cursor's voice, its wave program starting at the helper's first row, whatever the instrument's WAVE PTR says. Every turn is heard on a held note, without a new attack: in HOLD the arpeggio plays on from the step turned, setting a loop sets it going again, and the waveform changes at once. Nothing is written until SAVE |

The rows: row 1 holds the waveform and the first offset; each later step is a delay row of
speed - 1 ticks (at speed 1 the waveform again) holding its offset; then a jump (`FF`) to the loop
step, or `FF 00` to hold. Looping back to step 1 at speeds over 1 takes one more row, because a
delay holds the note before it. Offsets are GoatTracker's relative notes (00-3F up, 40-7F down),
and the waveform is the one PRESETS chose (pulse with the gate, 41, for a new arpeggio; the
one read, for rows already there). SAVE writes one byte at a time through the player's edit queue, as the table's
knobs do, only the bytes that differ, and blanks the rows a shorter arpeggio no longer needs.
It refuses with **ROWS IN USE** when it would write over rows past the ones it read that are not
blank (another program's), and with **TABLE FULL** at the table's end; the helper then stays open.
SEQ or any page change closes it too. Holding HOME shows its card.

The draft lives in the player, not in the song: on the cursor's voice, the wavetable's rows from
the helper's first row read as the draft's, for every note on that voice (a note of an instrument
whose WAVE PTR is there plays it too); the other voices play the song's rows, so a playing song
sounds as written on them. While the helper is open the player reads wave delays (the speed's
delay rows), and a draft that reaches notes past the song's frequency table widens it first:
the first key after such a turn may wait a few frames.

### Recording while the song plays

With **REC on and the song playing**, TRACKER and STEP record what you play (the keys still
sound). Every write goes through the player's edit queue (cell writes) or the lock table, as
the views' own edits, and is refused with the same large toasts (`SONG FULL`, `SAVING`,
`WAITING`, `LOCKS FULL`).

| Control | Records |
|---|---|
| Note key, in TRACKER | its note and the current instrument on the cursor's voice, in the row the voice's player is on when the key goes down, or the next row if the key is in the second half of it (the nearest row); a note replaces the row's note and keeps its command; a key past the end of the pattern goes to the pattern that plays next (the same pattern again while an orderlist repeat replays it) |
| Step key (the 16 leftmost), in STEP | the selected lane's note and instrument the same way, with the key off after it on the next empty row on a staccato lane; the pad toggles nothing |
| Other keys, in STEP | their own pitch on the selected lane |
| K1 / K2 | cutoff (32 per detent) and resonance (1 per detent), starting from LIVE's values, as a lock on the row the knob was turned in (never rounded to the next row); the value popup says `CUTOFF` (in Hz, as LIVE says it) or `RESONANCE` |

SETTINGS' **REC** item (popup `REC QUANTISE`; not saved) chooses `NEAREST` (the default), `OFF`
(the row the key falls in) or `COUNT-IN` (the nearest row, after one bar of the song's tempo,
rows per beat times four, that records nothing: a toast says `COUNT-IN`; it starts when the
song starts with REC on in a song view, or when REC is turned on there while it plays; a song
view opened while the song already plays records at once). During a count-in TRACKER's K1 and K2
do nothing; STEP's act as in LIVE. While recording TRACKER shows the recorded voice's playing
pattern, its bar on the player's row, so the notes appear where they land; its edit cursor
stays where it was and shows again when the song stops. With the song stopped REC is TRACKER's
cursor entry, as before.

**Transposes.** A note is written as it was heard: on an orderlist entry with a transpose (ORDER's
`+n` / `-n`, which holds until the next transpose) the transpose is taken off the note, so the
pattern plays it back at the pitch that sounded. A note the transpose would take below C-0 or
above G#7 is refused with `NOTE OUT OF RANGE` (the key still sounds). The transpose is the one
the orderlist gives the entry on the song's first pass (the nearest transpose before it).

The keys sound during a count-in but record nothing. Recorded notes go to the editor one cell
write at a time, with at most four waiting (a fifth key is refused with `WAITING`; a staccato
STEP key's key off counts as a second write). A key lands where it was played against what
was heard: the device places it 6.0 ms before it reads it (the output's double buffer, two
audio blocks less half a block on average, and the key's debounce), in NEAREST and OFF
alike, and K1's and K2's locks too, with no setting. In OFF a key in a row's first 6.0 ms goes to the row before; at a
pattern's row 0, to the last row of the entry that played before it, or row 0 itself where
that is not certain (the play started there, an orderlist repeat, the list's first entry). With REC off, or the
song stopped, nothing is recorded (REC stays on). What was recorded is the song's pattern and lock table, which
SAVE saves like any edit.

The note keys audition the selected instrument on the cursor's voice. The edit cursor's
subtune and the actually playing subtune are tracked separately, so selecting another subtune
does not silently restart playback or make TRACKER show the wrong orderlist.

The audition keeps what already sounds. An instrument the song never uses, a voice the packed
song omits, a note outside the song's range or a table of another encoding is prepared in
slices between frames and handed to the player at a block boundary, so the song keeps its
position and every held note and table its phase. A key you press still starts its note
normally, and an edit made while a note is held changes that note the way the edit says. With
the song stopped, only the voices you jam sound; the song's own notes never play.

### PUNCH

**FX on any song view** (STEP, TRACKER, ORDER, INSTR, TABLE), **or on LIVE while a song plays**, opens **PUNCH**: a page of six
momentary effects for a playing song, played on the **note keys 1-6** (the leftmost six, the keys
GLO's layer uses) as **held pads**. A pad works while its key is held and is undone exactly when
it is let go; several can be held at once. Nothing is written into the song, the sound or the
settings, and the song plays on under the page: **HOME** goes back to the song view (or to LIVE, where PUNCH opened over it), **SEQ** opens the song view used last over it (as from any view; HOME comes back to PUNCH), **PLAY** stops or plays the song as everywhere.

| Key | Pad | While held | Let go |
|---|---|---|---|
| 1 | **MUTE** | the song silent on chip A (its three voices muted at the chip's output, a digi drum too); the song's timing, envelopes and registers run on | the voices heard again where they are |
| 2 | **FILTER SLAM** | the song's filter shut: cutoff at the bottom, resonance 15, low pass only, every voice through it (the song's volume kept) | the song's own filter registers, as the song last wrote them |
| 3 | **PITCH DIVE** | every voice slows like a stopped tape: its pitch falls linearly to an octave down over 0.5 s (32 steps) and stays there; new notes dive with it | every voice's own pitch at the next frame |
| 4 | **STUTTER** | the beat from the press (the song's rows a beat, `ROWS/BEAT` on the [MIDI page](#the-midi-page), at the song's speed) repeats, rows, sound and all | the song comes back where it would have been had it played on: the player fast-forwards from the beat and takes over at the exact frame |
| 5 | **ECHO THROW** | the FX slot is a delay (the slot's own DELAY or PING-PONG with its time and damping, else DELAY), its feedback 96 and mix 72, and the song is sent into it | the send closes and the echoes ring on for 4 s; then the FX slot is the sound's own again |
| 6 | **CHIP SWAP** | the song's chip A on the other SID model (a 6581 profile plays on the 8580 R5, an 8580 on the 6581 R4AR), the song's character and expert settings kept | the song's own profile back; the swap and its return are the chip change SID MODEL makes, a few tens of milliseconds |

The **other keys do nothing** on PUNCH (no note sounds, nothing is recorded) and the page says
**KEYS ARE PADS**; GLO + a pad key is the pad (no mute or solo). With the song **stopped** the
pads do nothing and the page says **PLAY TO PUNCH**; a pad held when the song starts punches at
once, and stopping the song (or leaving PUNCH) lets every pad go. A STUTTER pressed while the
song is busy elsewhere (a seek, a widening of its tables) does not loop; release as usual.

The page: **PUNCH** at 2×, `HOLD 1-6, SEVERAL AT ONCE`, then the six pads at 2×, each its key's
number and its name: a held pad reversed (on the theme's highlight colour), the others in the
value colour with the number highlighted, all grey while the song is stopped; `KEYS ARE PADS` (or `PLAY TO PUNCH` in red) and
`HOME BACK` at the foot. The six pad keys glow dim while the song plays and a held one is lit.
A change of the pads draws within the frame's 200 cells (the pads catch up over a second frame
when all six change at once). The goldens are `tests/golden/lcd/punch.png`, `punch-held.png`
(pads 2 and 4) and `punch-stopped.png`.

## Help

**Hold HOME for 600 ms** in any view and a help card opens over it: the title bar (**HELP** and
the card's name, `app/help_view.h`), then up to eight lines at 2×, the control on the left and
what it does on the right. It is the one explanation on the device (the views draw no help line
of their own), so every view and page the panel reaches has a card of its own: LIVE, the menu,
SETTINGS, the MIDI page (its setup is RAM-only), CHIP, SCENE, each of the five song views (STEP,
TRACKER, ORDER, INSTR, TABLE: SEQ goes round them and SAVE saves the song), STATUS, ABOUT, the
glyph sheet (CHARSET), the SONG menu's actions and each of its pages: the list of files LOAD
and DELETE browse (**FILES**), SAVE AS's name and a confirmation; and the SID views: the browser
(**SIDS**), **NOW PLAYING** (its card is **PLAYING**), the browser's question (**UNSAVED**),
NOW PLAYING's question which voice to lift (**LIFT**) and [PUNCH](#punch) (**PUNCH**: the six
pads by their keys, PLAY and HOME).

**The card is the one for the state the view is in when HOME has been held**, where a control
means something else there:

| View, state | Card | What changes |
|---|---|---|
| LIVE on a slot's page (SELECT) | **LIVE SLOT** | ALG the slot's algorithm; K1..K4 named for that algorithm (OVERDRIVE: DRIVE, TONE, BIAS, MIX; UNUSED where it has none) |
| CHIP, the A/B tabs | **CHIP TABS** | ALG the tab; K1..K4 the chip's AGE, DAC, THUMP, BLEED |
| CHIP, the chip | **CHIP** | ALG the profile, EDIT + ALG the save target, SAVE stores it; K3 is NOTE THUMP (it changes where a note starts) |
| CHIP, a slot | **CHIP SLOT** | ALG the algorithm; K1..K4 named for it, as on LIVE SLOT |
| CHIP, EXPERT | **EXPERT** | ALG the page; K1..K4 as the page names them; MACROS RESET (a macro releases its overrides) |
| STEP, a step held | **HELD STEP** | K1..K3 the step's locks, K4 its waveform SET, EDIT + K the character's locks, PRESETS its note, LFO clears it, the key let go toggles it |
| STEP, the GROOVE page | **GROOVE** | K1 SWING, K2 K3 EUCLID (HITS, ROTATE), K4 the picked step's RATCHET, the keys pick a step, PRESETS moves it |
| STEP, REC on and the song playing | **STEP REC** | the keys record, K1 and K2 record locks; QUANT says SETTINGS' REC QUANTISE |
| TRACKER, REC on and the song stopped | **TRACK EDIT** | the keys write notes, ARP a key off, LFO clears, K1..K4 the row's instrument, command and data, PRESETS the instrument, EDIT + PRESETS inserts or deletes a row |
| TRACKER, REC on and the song playing | **TRACK REC** | the keys record, K1 and K2 record locks, QUANT the quantise; EDIT + K edits the cursor's row |
| SETTINGS on STORE | **STORE** | SAVE asks to format a foreign store (FORMAT?), SAVE again formats it (WIPES ALL DATA) |
| SETTINGS on RESET | **RESET** | SAVE asks (RESET?), SAVE again puts every preset and setting back to factory (KEEPS SONGS, PROFILES, MIDI MAP) |
| LAB, each page (OSC, ENVELOPE, FILTER, FILTER ENV, MOD, FX, MACRO, LAYERS) | **LAB OSC**, **LAB ENV**, **LAB FILTER**, **LAB F ENV**, **LAB MOD**, **LAB FX**, **LAB MACRO**, **LAB LAYERS** | K1..K4 named as the page's cards (FX: the slot's, named for its algorithm), ALG the page's choice; SELECT the page, ENV LFO and FX open theirs, SAVE keeps, EDIT + SAVE names, EDIT + LFO / ARP / SCL undo, vary, roll, EDIT + PRESETS reverts, SAVE + K learns (FX has SCL NEXT SLOT in its place) |
| LAB's name page (EDIT + SAVE) | **LAB NAME** | the keys type, SELECT the cursor, ALG the character, K1 the slot, SAVE writes; K2-K4 and the page buttons do nothing |
| SIDS, a tune chosen over an unsaved song | **UNSAVED** | SAVE discards the song's changes and plays the tune, HOME goes back; SELECT and ALG do nothing |
| NOW PLAYING, REC's question which voice to lift | **LIFT** | note keys 1-3 pick the voice, REC and HOME cancel; ALG does nothing |

**A card of more than eight lines has two pages**: its title bar says **1/2** (or **2/2**) where
it says HELP on a card of one page, and **SELECT** turns the page, either way; the page is drawn
as the card is, within the frame's 200 cells. LIVE, LIVE SLOT, CHIP, STEP and its states,
TRACKER and its states, ORDER and INSTR and each of LAB's pages have two (EDIT's tap, A/B, and
PRESETS are on LAB's hint line, which has no room on the cards).

**Every control a view takes is on its card.** A host test (`help_view.rs`,
`every_control_a_view_takes_is_on_its_card`) opens each view in each state above, feeds the view's
own input handler every button and encoder, alone and with EDIT held, each on a fresh power-on,
and looks for a line naming each control the handler takes (E+ or EDIT+ names EDIT held; a control
alone also covers EDIT + it where the view takes both). It adds what acts outside the handler:
HOME everywhere, SAVE where it has a meaning of its own (a USER slot on CHIP, the menu's and SONG's
pages' OK and a confirmation's yes, the song in a song view, SAVE AS's name, STORE's format and RESET), the keys and SEQ in a song view (EDIT + SEQ on
INSTR), and K1..K4 where the view turns the panel's knobs to its own page (CHIP). A view that
learns a control without a line fails it. A walk opens every state, holds HOME and reads the card;
each card (and each second page) has a golden (`tests/golden/lcd/help-*.png`).

- HOME only opens the menu or goes back when it is **let go before 600 ms**: a tap acts in the
  next frame after the release, so a hold never opens the menu first.
- **Any button or encoder** but SELECT on a card of two pages closes the card and does nothing
  else (SELECT does not move, ENV does not open LAB, SAVE saves nothing). **A note** plays as ever, as the view under the card
plays it (over a song view its instrument, and REC records it), and the card stays. The card
  stays after HOME is let go until a control closes it.
- The screen stack is four deep, LIVE included (LIVE, menu, SONG, a song view), and keeps one
  slot more for the card: a held HOME shows the card over a full stack too. MIDI learn (SAVE + a
  knob) has no such slot: on a full stack it toasts `NO ROOM FOR LEARN`.
- On SONG's pages HOME acts on its release as everywhere (back a page; a hold shows the page's
  card).
- **SAVE is the OK of every list.** Wherever ALGORITHM clockwise opens or chooses the highlighted
  item (the menu, SONG's actions, LOAD's and DELETE's files, SIDS' tunes), a
  clean SAVE does the same, and HOME goes back. A question (SONG's CONFIRM, SIDS' UNSAVED) is
  not a list: SAVE answers it and ALGORITHM does nothing there. A host test (`help_view.rs`,
  `save_opens_the_highlighted_item_on_every_list_screen_and_home_goes_back`) walks every state
  above and checks both, so a new list is covered without being named.
- Over the boot and MIDI learn's frame HOME keeps its own meaning (it ends the
  boot, or cancels the learn frame): no card there.

## CHIP

CHIP (the menu's first item) is a chip's sound a section at a time (`app/chip_view.h`; [the art
page](../art/README.md#chip) draws it): its profile and character, or one of the three effect
slots, for chip **A** or chip **B** (the title). What a tab shows and edits follows [which chip
the keys play](#which-chip-the-keys-play):

- the keys' setup (live's), on both tabs, with no song: chip B follows it, so its note says
  **FOLLOWS KEYS**;
- during a song, the A tab is the song's chip: it shows the song's setup and edits it (the
  profile and K1..K4; MIDI learn binds nothing there, since MIDI reaches chip A on its own
  only from M2e), and the B tab shows the keys' setup and edits it.

The effect slots are one chain on the mix of both chips: they show on both tabs, and the B
tab's note says **SLOTS SHARED**. **KEYS:A** or **KEYS:B** at the top right marks the tab of the
chip the keys play.

| Rows | Shows |
|---|---|
| 0-1 | the title **CHIP A** or **CHIP B** at 2× (yellow while the focus is on the tabs, below), **KEYS:A / KEYS:B** small on the right on the keys' chip |
| 2 | the section tabs **CHIP, DIST, MOD, FX**: the focused one yellow (the CHIP tab grey instead while the focus is on the A/B tabs, whose K1..K4 turn the chip's) |
| 4-6, 7 | the section's choice at 3×, and under it its names in the hint colour: the chip's model (6581, 8580) and profile (R2, R3, R4AR, R5, WORN, or **USR 3** when USER 3 was picked) over MODEL and PROFILE; or the slot's algorithm over ALGORITHM. With a save target the names read **SAVE TO USER 3** in yellow (**SAVE TO USER 3 -** while the slot is empty) |
| 9-14 | the section's four controls in the knobs' places (K1..K4 left to right, as LIVE's knob row): its label small in the knob's readable text colour (AGE, DAC, THUMP, BLEED; a slot's named for what they do in its algorithm: OVERDRIVE has DRIVE, TONE, BIAS, MIX), its value 0..127 at 3× in white (2× from 100: three digits do not fit a column), a bar in the knob's accent colour and the knob's name K1..K4 in the neutral hint colour. A control the algorithm does not use, and every control of a slot that is off, has dark grey labels, values and bars; the knob tags remain readable |
| 16-21 | the other sections at 2×, a line each: DIST, MOD and FX with their algorithms (OFF dark grey); with a slot in focus, the chip's model and profile and the other two slots |
| 27 | the tab's note (SONG SETUP  SLOTS SHARED, FOLLOWS KEYS  SLOTS SHARED, SLOTS SHARED WITH CHIP A; nothing on chip A with no song) in the hint colour; what the controls do is the [help card](#help)'s, by the focus |

The focus is on the tabs, the chip, a slot or EXPERT; the yellow tab (or title) shows it.

| Control | On the tabs | On the chip | On a slot |
|---|---|---|---|
| SELECT | moves the focus: the tabs, CHIP, DIST, MOD, FX, EXPERT (it stops at either end) | the same | the same |
| ALGORITHM | the B tab clockwise, the A tab counter-clockwise | the next profile clockwise, the one before counter-clockwise: the five built-in ones, then USER 1..8 (it stops at either end) | the slot's next algorithm clockwise, the one before counter-clockwise (it stops at OFF and at the last) |
| EDIT held + ALGORITHM | | steps the **save target**: USER 1..8, or OFF (below) | |
| K1 / K2 / K3 / K4 | as on the chip | age / DAC sloppiness / output thump / filter bleed (32 detents end to end) | the slot's Amount / A / B / Mix (32 detents end to end, [curved](#knob-curves)) |

The slot in focus is the selected slot, the one SCL selects and the EDIT shortcut turns:
SELECT onto a slot selects it (and the popup says so), and SCL on a slot moves the
focus with it. A profile changes from the next 10 ms tick, as its CC does (a chip reset, once
the new chip is prepared, 70 to 110 ms later, the first 8580 after power-on about 150 ms:
held notes attack again on the new chip); the
page shows it at once, and the model follows it. The
character's controls glide, as from MIDI ([Chip character](#chip-character)). Everything else
plays as on LIVE: the note keys, MASTER, OCT-/OCT+, SAVE (save settings, or held + a knob
for MIDI learn, which picks the parameter K1..K4 turn on the page: AGE for K1 on the chip),
and HOME back to the menu. A change
from MIDI shows on the page at the next frame.

**EXPERT.** One SELECT stop after FX opens four pages of independent controls; ALGORITHM
steps pages, clamped at either end. K1 and K2 are the upper pair, K3 and K4 the lower pair,
each explicitly tagged K1..K4 in the neutral, readable hint colour. Names are at 2× in the
physical knob's accent colour; values, including their units, are at 2× or 3×. Empty positions
on the last page do nothing. Each detent moves
one raw step out of 127; the popup names the parameter, shows its value in units and keeps
the theme's popup colours. EDIT + K1..K4 still turns the selected effect slot.

| Page | K1 | K2 | K3 | K4 |
|---|---|---|---|---|
| 1/4 | 6581 curve | 6581 range | 8580 curve | nonlinearity |
| 2/4 | filter bias | filter bleed | DAC kink | DAC leakage |
| 3/4 | combined waveform strength | noise write-back | output thump | external low-pass corner |
| 4/4 | external high-pass corner | voice DC offset | unused | unused |

Curve and range are normalized percentages of the model's setting coordinates, not Hz.
Nonlinearity shows 100% for a factor of one; bleed and leakage show fractions as percentages.
`R` is the DAC's 2R/R ladder ratio; `DC` is a voice-DAC unit, not volts. External corners show
Hz. Combined strength uses three bands of the raw range (WEAK, MED, STRONG); noise write-back
shows OFF or the number of connected taps (1 TAP through 8 TAPS). Model-specific controls
remain named on both models; an inapplicable control's name and value are dim and it says
**N/A** on the page, while its knob tag remains readable.
Its popup also says **N/A**.

Expert edits stay until a related macro moves: AGE releases the two curves, range and
nonlinearity; DAC releases kink and leakage; THUMP releases output thump; BLEED releases filter
bleed. Other independent settings stay. DAC's bit errors have no expert control of their own:
they follow DAC whatever kink and leakage are set to. A new base profile releases all expert overrides.
EXPERT's help card says it: **MACROS RESET**. During a song the A
tab edits the song's expert setup, not the keys'; its knobs cannot be MIDI-learned. B edits
the keys' setup.

**USER profiles.** A USER profile is a base profile, the four character controls and the
expert overrides (including values that follow the profile/macros),
stored by name USER 1..8 ([format](profile-format.md)). The picker (ALGORITHM on the chip)
runs the five built-in profiles, then the slots that hold one; an empty slot is skipped, and
a step that finds only empty ones to its end stays where it is and says which: **USER 4
EMPTY**. Picking one applies it as any profile change does (the spare chip is prepared a
slice a tick, then swapped in; its four controls glide), and the choice's profile word reads **USR 3** (the popup says **USER 3**)
until another profile or the model (CC 25) is chosen. CC 85 reaches them too, above the
built-in ones (values 5..12; an empty slot does nothing).

To store the sound: with the focus on the chip or EXPERT, **EDIT held + ALGORITHM** steps a **save
target** through USER 1..8 and OFF without changing the chip, shown in yellow under the choice
(**SAVE TO USER 3**); the target clears on the A/B tabs, an effect slot, or when the view
closes. **SAVE** then stores the tab's base profile, four controls and expert overrides into the target, or,
with no target, back into the USER slot the tab was picked from; with neither it saves the
settings, as elsewhere ([SAVE](#save)). A slot that holds a profile asks first
(**OVERWRITE USER 3?**): SAVE again stores, HOME keeps it. The toast **SAVED TO USER 3** comes
when the store commits (**SAVED TO USER 3 (GAPS)** when held flash operations were forced, as
for the settings). On a song's chip A the tab's setup is the song's (not the keys', and not a
parameter lock's value), and picking a USER there sets the song's setup.

**The EDIT layer stays, as a shortcut.** EDIT + K1..K4 and SCL were the slots' stopgap
until this view (ENV was too, the next algorithm, until it opened [LAB](#lab)). They stay in every view, because they are a player's: they turn an effect
while the scopes and the keys stay in sight, one hand on EDIT, without the presses
that reach CHIP; they cost nothing and conflict with nothing (EDIT is a hold
nothing else uses, and on the CHIP view they act on the same selected slot, so the page shows
what they turn). The CHIP view is where the slots are seen and named in full. ENV, LFO and FX
have the jobs their names suggest since LAB (the envelope, the modulation, the effects); SCL
may get its own (a scale) later, and then the shortcut keeps EDIT + K1..K4.

## LAB

LAB (the menu's LAB, after SONG; `app/lab_view.h`; [the art page](../art/README.md#lab) draws
it) is where one LIVE sound is shaped with every parameter in sight
([LAB's design](https://github.com/dsablic/sidou/blob/v1.6.0/docs/plans/2026-10-25-lab-design.md)). The menu's LAB takes the menu's place, so
**HOME** goes back to LIVE, the sound kept as edited. It opens at OSC from the menu, and from
LIVE at a page: **ENV** at ENVELOPE, **LFO** at MOD, **FX** at FX. A [lifted sound](#lift-a-sound)
opens it over NOW PLAYING, and HOME goes back there.

**SELECT** steps the ten pages, clamped at both ends: **OSC**, **ENVELOPE**, **FILTER**,
**FILTER ENV**, **MOD**, **LFO**, **FX**, **MACRO**, **LAYERS**, **TABLE**. **LFO** pressed on MOD goes to
the LFO page, and on the LFO page back to MOD. **ENV**, **LFO** and **FX** step to ENVELOPE, MOD and FX. A slot's algorithm is
ALGORITHM on the FX page (OFF included: a slot turned to OFF is bypassed, what ENV's cycle
through OFF once did). On every page:

| Rows | Shows |
|---|---|
| 0-1 | the page's name at 2× in yellow, its place (`2/10`) on the right |
| 2-3 | the sound's name at 2× in white, `*` while it differs from the sound as loaded; **A** or **B** on the right, reversed, while EDIT's tap compares; **A** outlined during a peek (EDIT held + a key) |
| 4-17 | the page's drawing |
| 19-20 | ALGORITHM's choice at 2× (dark grey while it is off), ALG small on the right (ENVELOPE's also ALL SOUNDS) |
| 22-27 | the four cards in the knobs' places, as LIVE's knob row: the card's name small in the knob's colour, its value at 3× in white (2× when it takes three characters), a bar and the knob's name |
| 29 | the hint line: LAB's gestures, a phrase every 2 s (`EDIT A/B  +LFO UNDO  +ARP VARY`, `EDIT +SCL ROLL  +SAVE NAME`, `SAVE KEEP  SELECT NEXT PAGE`, `EDIT+KEY PEEK A  REC SEND`); for 6 s after a send, what it [dropped or approximated](#send-a-lab-sound-to-the-song) (`NOT SENT: FX TUNE`, `APPROX: PWM FILTER`, by turns when both) |

A card or the choice that turns is lit (its name in reverse video, and a card also with a glow of
the knob's colour three pixels around it) for a second instead of the
value popup; PRESETS opens no popup either (the header names the sound).

**The macro links** belong to the sound (kept with it, undone and compared with it) and act wherever
the cutoff or the width moves: LIVE's K1 and K3, LAB's cards, CC 74, the mod wheel and the filter
LFO. They are terms on top of the parameters, which stay as set: a link back at `0` gives them back.
FILTER's RESO card and LIVE's K2 show the resonance the chip has (with RESO LINK's term), OSC's PWM
card the depth it has; when K1 turns and its link moves RESO (FILTER) or PWM (OSC), that card lights
with K1's. The resonance follows the cutoff within a 10 ms tick. MACRO draws the two links as
graphs: the resonance over the cutoff's place on K1's walk, the PWM's depth over the width, each
with the point the sound is at now; a graph with no link is a dark flat line.

| Page | K1 | K2 | K3 | K4 | ALGORITHM |
|---|---|---|---|---|---|
| OSC | PULSE: the pulse width, LIVE's walk (`50%`); RATIO on a mono-sync sound without the pulse bit (SYNC LEAD), the sync ratio's semitones | PWM: the pulse-width LFO's depth, 32 detents on a square law, fine near off (`25%`) | PWM HZ: its rate, 32 detents from 0.05 to 12.75 Hz, even in pitch (`.05`..`0.87` in hundredths below 1 Hz, then `1.0`, `13`) | TUNE: the fine tune, a cent a detent (`+20`) | TRIANGLE, SAW, PULSE, NOISE, TRI+SAW, TRI+PULSE, SAW+PULSE, TRI+SAW+PUL, TRI RING, SAW SYNC, PULSE SYNC |
| ENVELOPE | ATTACK | DECAY | SUS (the sustain level) | RELEASE (0..15, a step a detent) | INSTANT, AUTHENTIC: the envelope mode, the instrument's for every sound (ALL SOUNDS) |
| FILTER | CUTOFF: LIVE's K1 walk, the cutoff the chip has now | RESO | VOICES: the voices routed to the filter (`123`, `-` none) | LFO: the filter LFO's depth, `0` (off) to `32` of K1's detents each way, a triangle (up first) at the rate OSC's PWM HZ sets, shown on the card's name line (`LFO1.3HZ`); turned up from off on a sound with no rate yet, the rate starts at 1 Hz; the drawing dots the band the cutoff sweeps | LP, BP, HP, NOTCH (from another mode MIDI set, the next one the turn's way) |
| MOD | VIB HZ: the vibrato's rate, 24 detents from 0.5 to 12.7 Hz, even in pitch | DEPTH: 0, then 31 detents from +-4.7 to +-99 cents, even in ratio | DELAY: 0, then 23 detents from 40 ms to 1.27 s, even in ratio (in 10 ms) | RATE: the arpeggio's rate, as LIVE's ARP + K1 (`3FR`: a note every 3 frames of 50 Hz, then `1/32`, `1/16`, `1/8` of the MIDI clock); dark grey while ARP is off, and set all the same. The velocity target, which this card had in 1.0, is NRPN 6/1's | ARP OFF, ARP UP, ARP DOWN, ARP UP-DOWN, ARP PLAYED |
| FX | the selected slot's Amount | A | B | Mix (named for its algorithm, as on CHIP; dark grey where it has no use; along each control's [curve](#knob-curves)) | the slot's algorithm, OFF included |
| MACRO | RES LNK: RESO LINK, `-8` to `+8` (`0` none): the resonance follows the cutoff, the link times the cutoff's distance below the middle of K1's walk, in 8ths of a step a detent of it (positive: it rises as the cutoff closes; negative, a squelch: as it opens), on top of RESO, clamped | PWM LNK: PWM LINK, `-8` to `+8`: the PWM's depth follows the width, the link times the width's distance from 50 % in 8ths, on top of PWM | dark, unused | dark, unused | no choice: the line says `LINKED` or `NO LINKS` (dark) |
| FILTER ENV | ATTACK | DECAY | SUS | RELEASE (each `0..15`, the SID envelope's timing; the drawing is the envelope's, a dot following the note) | DEPTH `-63..+63`: the cutoff moves by the depth times 32 at the envelope's peak, up or down; `ENV OFF` at `0` (dark) |
| LFO | EDIT: the LFO the page edits, `1` or `2` (the header says `LFO 2`) | DEST: `PCH` (every layer's pitch), `PW` (every layer's pulse width), `CUT` (the cutoff), `VOL` (the chip's volume) | RATE: 32 detents from 0.05 to 12.75 Hz, even in pitch, as PWM HZ (`.05`, `2.8`, `13`) | DEPTH: `-63..+63`, the sign inverting; at 63 an octave each way, half the width or the cutoff's range, the volume from 15 to 0 | the shape: `LFO OFF`, `TRIANGLE`, `SAW UP`, `SAW DOWN`, `SQUARE`, `S&H`; turned on from off with no depth, it starts at RATE 20 (about 2 Hz) and DEPTH 16; free-running, not restarted by a note |
| TABLE | STEP: the step the other cards edit, `1`..the last, then `NEW` (up to 16): a WAVE or NOTE turn there adds a step, a copy of the one before | WAVE: the step's waveform, `OFF` (silent), `TRI`, `SAW`, `PUL`, `NOI`, `T+S`, `T+P`, `S+P`, `TSP`, `TRR` (tri ring), `SAS` (saw sync), `PUS` (pulse sync); a turn counter-clockwise from `OFF` is `END`, which ends the table before the step; an imported control outside the list shows as hex (`88`) and turns to the nearest | NOTE: the step's pitch from the key, `-24..+24` semitones; an imported absolute note by its name (`C-4`), a semitone a detent | FRAMES: each step's length, `1..16` frames of 50 Hz | `TABLE OFF`, `PLAY ONCE` (the last step holds), `LOOP FROM 1`..`LOOP FROM n`; turned on from off on a sound with no steps, step 1 is the layer's waveform at `0`; on a layered sound the table plays on the layer LAYERS' EDIT picked as it was turned on (`TABLE L2`) |
| LAYERS | EDIT: the layer OSC and ENVELOPE edit (`L1`..`L3`, dark on one oscillator); their header says `OSC L2` | TRANS: the edited layer's transpose, `-24..+24` semitones | DETUNE: its detune, `-99..+99` cents | LEVEL: the edited layer's level, `0..100` % (on ONE OSC the whole chord's), shown as a bar and a number under each layer; the filter routing of each layer is FILTER's VOICES (layer n is voice n) | ONE OSC, TWO OSC, THREE OSC: how many oscillators a note plays, one a voice (`ONE OSC: SYNC` on a one-voice sync sound, which keeps one) |

EDIT held turns the cards as without it. **SCL** selects the next slot, as everywhere (on FX the
page follows it); alone it waits for EDIT a moment (EDIT + SCL is the roll whichever finger lands
first), and selects the slot when it is let go, or as soon as another control is used while it is down. The keys play and the song plays on as everywhere: OCT, PLAY, SEQ, GLO,
MASTER and PRESETS do what they do in every view. **REC** is LAB's own: it sends the sound to
the song ([below](#send-a-lab-sound-to-the-song)).

**SAVE** keeps the sound with one press, whatever the page. A USER sound is kept in its own
slot (its name stays); any other sound goes to the lowest free slot of the sixteen as `LAB 01`..
(its number is the slot's), and from then on it is that USER sound: its `*` goes, it is the
sound as loaded. The toast, once the store has written it: `KEPT AS U03 LAB 03` (a new slot) or
`KEPT U03 LAB 03` (in place), with `(GAPS)` when held store operations were forced; the store's
refusals read `STORE FOREIGN: NOT SAVED`, `STORE ERROR: NOT SAVED` and `STORE FULL: NOT SAVED`.
A second SAVE while one is being written toasts `SAVING: WAIT` and writes nothing. With all
sixteen slots full, SAVE on a sound that is not a USER one toasts `USER FULL: EDIT+SAVE` and
writes nothing (a USER sound still keeps in place). SAVE held while a knob turns is MIDI learn
for that card's parameter on every page (on FX the selected slot's control; the toast names it:
`LEARNED CC 21 -> PWM DEPTH`), and SAVE + HOME is learn's clear, as everywhere. OSC's K1 on a
sync sound without pulse is the ratio, which has no CC (`RATIO: NO CC`). LAB composes under learn's frame; the frame forwards
nothing to it.

**EDIT + SAVE** (EDIT held first, as the help card teaches) opens the **name page**, a mode of
LAB (`KEEP AS`, everything at 2x): the slot (`SLOT U03`, with `FREE` or `USED` and a used slot's
name under it) and the name, twelve characters with the cursor reversed. It opens on the sound's
own slot with its own name, or on the lowest free slot as `LAB nn` (the first slot when all are
full: K1 chooses). **K1** turns the slot (the automatic name follows it until the name is the
player's); the **note keys** type at the cursor (the first 26 keys A to Z, the 27th a space) and
step it on, making no sound; **SELECT** moves the cursor; **ALGORITHM** changes the character
under it (space to underscore, as SAVE AS does); the first typed key on an automatic name starts
a new one. **SAVE** writes it (the spaces around the name trimmed; none left, the automatic
name): a slot that holds a sound asks once more (`OVERWRITE U03?`, `SAVE AGAIN`; any other
control cancels the question). The toast is the keep's. **HOME** leaves the page without writing
(the next HOME is LAB's: back to LIVE).

**EDIT tapped alone** compares (A/B): on an edited sound the edit (**B**) is put aside and the
sound as kept or loaded (**A**, the `*` gone) plays, the header showing `A`; the next tap plays B
again (`B`), and so on. It acts when EDIT is let go, and only if nothing else was pressed or
turned while it was down: EDIT + a knob, LFO, ARP, SCL, SAVE or PRESETS are combinations and
never compare, and EDIT keeps its meaning everywhere else. On a sound that is its base it toasts
`NOTHING TO COMPARE`.

**EDIT held + the note keys peek at A:** a key pressed while EDIT is down plays the sound as kept
or loaded (A) for as long as EDIT is held, the header showing `A` outlined (not reversed, as
comparing shows it); letting EDIT go gives the edit (B) back, and compares nothing. While A plays
already (comparing), a peek keeps it. Any other control used during a peek gives B back first
and then acts on B, so nothing of A is edited by accident. A peek is no undo step, and on a sound
that is its base it plays the sound as it is. A card
or the choice turned while A plays makes A the edit: comparing ends there, and B's difference
from it is one undo step (below), so B is not lost. Comparing also ends when another sound loads
(PRESETS, a program change).

**EDIT + LFO** undoes, sixteen steps back (`UNDO (3)`: the steps left; `NOTHING TO UNDO` when
none are), whichever finger lands first (LFO first shows MOD on the way, which is harmless). A step is a card's run of turns (until another control is used: one detent or twenty,
one step), a run of ALGORITHM (ENVELOPE's, the envelope mode, too), **EDIT + PRESETS** (the revert
to the sound as kept or loaded) and A becoming the edit. The seventeenth step drops the oldest.
The steps last across HOME and back; another sound loading forgets them (undoing past a load
would mix two sounds). There is no redo. While A plays, EDIT + LFO gives B back. The steps share
52 bytes, so sixteen card turns fit, but a roll takes about a dozen: after rolls fewer steps are
kept.

**EDIT + ARP** (whichever lands first) varies the page a little, as STEP's MUTATE: each card the page uses moves 1 to 3
detents either way, and one time in four ALGORITHM's choice a step (not ENVELOPE's: the envelope
mode is every sound's); on FX with the slot off, the choice. **EDIT + SCL** (whichever lands first) rolls the voice as
DICE does (the waveform with its ring or sync, the envelope, the cutoff, resonance, mode and
routing, a pulse's width, the vibrato's depth); the effect slots, the arpeggio, the PWM and the
fine tune stay, and so do the sound's name and its base (it is still the sound being shaped, now
with a `*`). Each is one undo step and toasts `VARIED` or `ROLLED`. A result is **never silent**:
LAB holds every result to an estimate of what a C4 held for 500 ms would give on the chip
(`lab_audible`, app/lab_edit.h: the waveform, the pulse's width, the envelope, the filter's mode
and cutoff against the note), and refuses one under -38 dBFS, where -40 dBFS is silent; the host
tests prove no sound it passes renders under -40. A result is **never the same twice**: not the
sound before it, not the last result. A refused result is tried again (a variation 8 times, then
the smallest moves; a roll 16 times); if none passes the sound stays and the toast says
`NOTHING AUDIBLE` (a sound with no waveform varied on ENVELOPE, say). With a TABLE, the estimate
follows the steps a held C4 plays in the first 500 ms: the loudest steps, their share of the time
and a 3 dB margin (a step with the test bit is silent). A roll rests the table of the layer it
reshapes (its steps stay for ALGORITHM to turn on again); a variation on TABLE with the table off
starts a new one-step table.

### Send a LAB sound to the song

**REC** in LAB writes the sound into the song (1.5, the song bridge:
[the design](https://github.com/dsablic/sidou/blob/v1.6.0/docs/plans/2026-10-30-1.5-design.md#2-labs-song-bridge), `app/lab_song.h`) as a plain
GoatTracker 2 instrument: into the song's **lowest free instrument** (all 25 bytes 0), its
programs after each table's last row. The toast says where: `SENT AS I0F LAB 03` (the instrument
in hex, the sound's name, which the instrument takes, all of LAB's 12 characters). It is written
through the song's edit queue a byte at a time, so the song plays on; INSTR's cursor goes to it,
and INSTR opens on it the next time SEQ reaches it, through STEP or not. STEP sets the lane's
instrument again after that, as it always has, or at once when its SELECT or PRESETS picks one.
**EDIT + REC** writes it over **INSTR's instrument** instead: a used one asks first (`REPLACE I05? EDIT+REC`; EDIT + REC
again within 4 s replaces it). An unedited instrument sent before keeps its rows: the new
programs go where they were, the rows they no longer need blanked; any other instrument's rows
stay as they are and the new programs go after the tables' last rows. Refusals: `NO SONG`,
`WAITING` (a write still going), `NO FREE INSTR`, `TABLE FULL`, `ROWS IN USE`, the song's own
(`SAVING`, `SONG FULL`).

| The sound's | Written as | How close |
|---|---|---|
| waveform, ring, sync | the wave program `ctrl+gate 00`, `FF 00`, and the same waveform as the first frame's | exact |
| AD, SR | the instrument's AD and SR, GoatTracker's hard restart (gate timer 2, HR on); an attack of 0 is raised to 1 | exact (the hard restart added; the hint line says `ATTACK`) |
| pulse width (a pulse waveform only) | the pulse program's `8H LL` row | exact |
| PWM depth and rate, PWM LINK | a pulse loop of about five rows (climb to the top, then the whole band down and up), the link baked into the depth | approximate: it starts from each note, moves in 50 Hz steps, made up for GoatTracker's pulse rest at tempo 6 |
| cutoff, resonance, mode, routing | the filter program: the mode and resonance (RESO LINK baked at the cutoff), the cutoff's top 8 bits; routed to the voice TRACKER and ORDER show | the 11-bit cutoff to 8; it takes over the song's filter while the instrument plays |
| filter LFO | a filter loop over the same band at the PWM's rate | approximate |
| vibrato | the vibrato delay and a calculated-mode speed row (a speed row the table has already is shared) | approximate: a cycle of 2S + 4 frames, a depth of a power of two |
| ARP on | the [ARP helper](#arp-helper)'s default chord (major; DOWN and UP-DOWN in their order) at the arpeggio's rate, and TABLE opens with the helper on its rows | the helper decides |
| TABLE (on the first layer, ARP off) | the wave program: a row a step (its waveform and GoatTracker's right byte: relative or absolute), a delay row of the step's frames less two (GoatTracker holds a delay row its value plus one frame), and a jump to the loop's step or `FF 00` (once: the last step holds); it replaces the waveform's one row, up to 33 rows | exact from the second step on (GoatTracker's first step also has the instrument's first frame) |
| one-voice sync, fine tune, the velocity, wheel and pressure targets, the effect slots; a table with ARP on or on layer 2 or 3 | nothing | dropped (the hint line says `NOT SENT: SYNC TUNE PLAY FX TABLE`) |

The sound goes with the instrument in the song's trailer (`LBnn`,
[song-format.md](song-format.md#sidous-trailer)), so pulling the instrument back, unedited,
gives this exact sound.

### Pull an instrument into LAB

On **INSTR**, **ENV** or **LFO** take the instrument under the cursor into LAB, which
opens at ENVELOPE or MOD, as they open LAB from LIVE (FX there is [PUNCH](#punch)). The pull is one undo step (EDIT + LFO
gives the sound before it back; the name stays the instrument's), and the sound takes the
instrument's name, its first 12 characters (`I05` for one without a name), with a `*`: a send
back keeps it. LAB opens over INSTR in the place of the LAB a send came from, so HOME goes back
to INSTR once, then to where that LAB was opened from. An instrument sent from
LAB and not edited since comes back exactly (`PULLED I05`). Any other is decoded: one-row wave
programs (a row of `00` keeps the first waveform), the send's own loops, a pulse or filter run
that turns back and forth (it becomes PWM or the filter LFO, at the rate of its longest swing)
and a calculated vibrato come back close; what could only be
approximated is in the toast (`I05 ~DRUM GATE`): a wave program of waveform and delay rows comes
back as a TABLE (up to 16 steps, the first step's length the table's FRAMES; `WAVE` when the steps
differ in length, it has more steps or its loop lands mid-step), `DRUM` (a program with wave
commands, `F0`..`FE`, which a table cannot hold), `SWEEP` (a one-shot pulse or filter sweep), `GATE` (another gate timer, no hard
restart, legato), `ARP` (an arpeggio: LIVE's chord arpeggio plays the keys held), `VIB` (an
absolute vibrato speed), `LFO` (a filter loop at another rate than the pulse loop: LIVE has one
LFO). The bend range and the three targets stay the sound's; the effect slots go off.

## SCENE

SCENE (the menu's item after STATUS) is M1e's prototype of M2's visuals: a
generative piece on the whole screen that reacts to what the instrument plays
(`app/scene.h`, `app/scene_scope.h`, `app/scene_intro.h`), and RED MOON RITE, a drawn duel
the music plays (below). SELECT and ALGORITHM step between the pieces (the same step; a toast names the piece, on entry too); everything else plays as on
LIVE, so the keys and MIDI move the piece, and K1 (cutoff) and K2 (resonance) set
its mood. The piece starts again from its beginning each time it opens.

| Piece | Note-ons | Envelopes (ENV3) | Pitch | Cutoff, resonance |
|---|---|---|---|---|
| DEMO | the logo's glow sweeps into the colour of the hit (a kick red, a snare yellow, the bass orange, an arp green, a hat cyan) | | | the stars drift faster while notes sound, more with the cutoff open |
| FIRE | flare that voice's flame (voice 1 the left third, 2 the middle, 3 the right) | heat its flame; silent, it burns low: a flame a cell row or two high, red, never dark | higher notes burn higher | the cutoff how hot it looks (red, up to yellow and white near the bed); the resonance a little taller |
| PLASMA | drop a bright ring that grows from a place | speed it up (silence runs it at an eighth) and voice 3's warms it | the pitch class sets the ring's place across, the pitch its height | the cutoff its speed, the resonance its twist |
| SCOPE | | each voice's lane (voice 1 at the top) traces its waveform as heard, as tall as its envelope; silent, a flat line | each octave up shows a cycle more (1 to 4) | |

A voice that makes no sound (SYNC LEAD's voices 2 and 3) counts as silent. SCOPE shows the
chip the keys play (the tap follows them): green traces for chip A, amber for chip B, each
with a dimmer halo, triggered at its rising crossing so a held note stands still; a lane
changes 8 times a second.

### RED MOON RITE

The last piece (M2f) is a drawn duel of two barbarians under a blood moon
([art](../art/README.md#red-moon-rite)), played by a song with SIDOU's drum kit by its beats
(below), and by anything else, the keys, MIDI, Bluetooth or a song without the kit, by its notes. Its pictures are an [art pack](art-pack.md) in the store, sent from the
Library page (**RED MOON RITE art**, [library.md](../manual/library.md#2-the-files-on-the-fm-1)).
Without them the piece is SIDOU's logo intro (the DEMO piece), played by the same music: the logo
between two drifting starfields, its glow in the colours played; its toast says `RED MOON RITE ART: LIBRARY`. The art takes over
within a third of a second of arriving, and the intro comes back if the pack is deleted or the
store formatted. What moves it (`app/scene_song.h`, `app/scene_rmr.h`):

| A song with the kit | The duel |
|---|---|
| a kick | the leader raises his sword and chops overhead |
| a snare | the other parries, a spark where the blades meet, and the leader loses a notch of stamina |
| a hi-hat | both shift between their two guards |
| the bass | a high note gives the right barbarian the lead, a low one the left, and the pair drifts toward the one giving ground |
| the fill, the last beat of every fourth bar | the leader's spinning attack, which disarms the other: his sword spins away and sticks in the flagstones; on the first beat after it sticks he pulls it free. Nobody attacks while he is unarmed |
| an arp or lead note | the torches flare |
| the cutoff (K1, or the song's filter) | the sky's palette: low dark, high bright, wiped down a row a frame |
| a bar's first row | an empty stamina blade fills again |

**With a song:** the voices' roles and the drums come from the song's `SCNE` chunk
([song format](song-format.md)), else they are guessed: a voice whose instrument's wavetable
starts with noise is the drums (a kick under MIDI note 100, a hat from 106, a snare between,
by the first wavetable step's note), the lowest of the others the bass, the rest the arp. A
BASS+DRUMS voice (1.5; set in DICE's frame) is the drums where it plays the NEW song's KICK or
SNARE, both the drums and the bass on DICE's drum over the bass, and the bass elsewhere; an ACID voice (1.8) is the bass.
A row is each row of voice 1; the bar has 4 beats of the `MIDI` chunk's rows a beat (4 by
default). The bass is high above the middle of its range over the current and the last bar.
A muted voice plays no part: muted drums stop the chops and parries.

A song has the kit when its `SCNE` chunk names a DRUMS or BASS+DRUMS voice, or leaves a voice
AUTO while one of its instruments starts with noise.

| Notes (the keys, MIDI, Bluetooth, a song without the kit) | The duel |
|---|---|
| a note on chip A (a song's voices, or the keys there) | the left barbarian attacks; on chip B the right one |
| C4 and up / under C4 | an overhead chop / a low sweep |
| a second note within a third of a second | the other parries, a spark where the blades meet (bigger the harder the key; a hard one shakes the screen), and the attacker loses a notch |
| three notes at once | the torches flare |
| a note held a second with no new one | the pair circles, drifting and shifting guard |
| a fast run (notes under a quarter of a second apart) | from the fourth, a flurry of quick strikes, each blocked |
| a long run, 16 notes | the spinning attack and the disarm; the sword is pulled free 1.6 s after it sticks |
| the cutoff | the sky's palette, as above |

A second after the last release the torches hold still, and once the duel has settled nothing
changes.

## Presets

SAW LEAD, PWM BASS, SYNC LEAD and NOISE PERC (PRESETS, the big encoder, or the menu's PRE; program
change 0..3). SYNC LEAD plays
one note at a time: voice 3 runs silently at the note's pitch and voice 1, hard-synced to
it, 2.75 times higher, so voice 3 sets the pitch and the ratio the timbre.

**Each preset keeps your edits** while another plays: turn PRESETS away and back and the
cutoff, resonance, pulse width, waveform, envelope, filter, expression settings, sync ratio and
[chord arpeggio](#chord-arpeggio) you had are back (the effect slots, the chip and the volume are not the preset's and stay as
they are). A preset that differs from its factory settings shows a `*` after its name on
LIVE's header, in the popup and in the menu's PRE (`SAW LEAD*`). **EDIT held + PRESETS** puts
the current preset back to its factory settings and forgets its edits. A MIDI program change
loads the factory's settings over any edits the preset kept, as before. The memory is not
saved: a power cycle brings back the preset that was current, with its edits as the settings
keep them (the settings record is unchanged), and the other presets' edits are gone. On MIDI
out, PRESETS sends the program change and then, as CCs, the restored parameters that differ
from the preset's factory values.

**The USER sounds** (the sounds [LAB keeps](#lab), U01..U16) follow DICE: PRESETS clockwise from
DICE goes to the lowest USER sound, then the next, the empty slots skipped; anticlockwise goes
back; the last one clamps (DICE alone still rolls again at its end). A USER sound loads as a
preset: its sound, its three effect slots and its name (the header, the popup and the menu's PRE
say it, `LAB 03` or what it was named, `*` once edited) and the voices released; a built-in or
DICE after it leaves the slots as they are, as before. **EDIT held + PRESETS** puts a USER sound
back to the sound as kept. The edits of the USER sound last left (one shared place, not one a
slot) come back when it is loaded again, until another USER sound is left edited; a built-in's
kept edits are never touched by it. A MIDI program change knows the built-ins only.

**Known limit:** voice 1's frequency register tops out (0xFFFF, 3.85 kHz) from note 90
(F#6), and from lower notes bent or with vibrato upward (note 88 at a bend of +2
semitones, lower at wider bend ranges). Voice 1 then stays there: the pitch is still
right, but the ratio falls, and the timbre thins, toward the top.

### DICE

One more place on PRESETS, after NOISE PERC: **DICE, a new sound at every turn**. Turning
clockwise from NOISE PERC lands on DICE and rolls a sound; clockwise again, while on DICE, rolls
another at each turn (the header says `DICE 07`, the number of the roll, two digits, counting from
power-on). Counter-clockwise goes back to NOISE PERC; clockwise again brings back the last roll,
not a new one. A roll picks a waveform (saw, pulse, triangle or noise; ring on some triangles,
sync on some saws and pulses), an envelope, a cutoff in the middle of K1's range, a resonance, a
filter mode (mostly low-pass, sometimes band-pass, high-pass or a notch) with every voice in the
filter, a pulse width on a pulse, and now and then a vibrato. It leaves the effect slots, the
chip, the octave and the volume as they are: they are the instrument's, not a preset's. The
knobs turn a roll like any sound, and DICE shows no `*`. EDIT held + PRESETS on DICE puts back
its base (SAW LEAD's settings) and forgets the roll.

DICE is the panel's: on the instrument's channel a MIDI program change selects 0..3 and the USER
sounds (16..31), never DICE, and on MIDI out the roll goes as CCs, parameter by parameter, with no
program change. A MULTI part takes a roll with program 4, a copy of the instrument's sound as it is.
The first roll after power-on toasts `LAB KEEPS 16 USER SOUNDS` (unless a USER sound is kept
already): SAVE in LAB keeps the roll. The
settings keep the roll's parameters like any sound's and bring DICE back on power-up (its number
starts from 0 again).

## Chord arpeggio

The C64's signature sound, playable: **hold a chord and one voice steps through its notes at the
frame rate**, the buzzy arpeggio C64 tunes play a major chord as (0, 4, 7) because the chip has
three voices and the tune needs the other two. **ARP** on LIVE switches it on and off (on its
release); while it is on a badge at 2× under LIVE's band says so, readable at arm's length:
`ARP 3F UP 1OCT` (ARP in yellow, then the rate, the order and the span in white).

- **One voice.** The first key held starts a voice on the cycle's first note (an attack as
  usual); each key after it joins the cycle at once, keeping its time, and every note change is
  the voice's frequency alone: the gate stays on, so there is no new attack and no click, and
  the change lands between two of the chip's rendered blocks (2.9 ms) at a 100 Hz tick. Letting
  go of a key takes it out of the cycle (the note that sounds plays out its step); letting go of
  the last releases the voice with the preset's release, at the pitch it had. The other two
  voices are free: nothing else plays on them, and over a song on chip A (KEYS A) the arpeggio
  takes one voice from it, not three. Its lane on LIVE shows the note it steps to.
- **ARP held + K1: the rate**, the frames a note: `1F` (50 Hz, a C64 player's frame), `2F`
  (25 Hz), `3F` (16.7 Hz, the default: each note of a held chord is heard, where 1F sounds like a
  wobble), `4F`, `6F`, `8F` (6.25 Hz); then the clock's, `/32`,
  `/16`, `/8`: a note every 32nd, 16th or 8th of a MIDI clock while one comes in (a start, FA,
  puts the next note a whole step away), and as many frames as the clocks (3, 6, 12: a 125 BPM
  clock) while none does.
- **ARP held + K2: the order**: `UP` (lowest to highest, the default), `DN` (down), `UD` (up and
  down, the top and bottom notes once each) and `AS` (as played: the order the keys went down).
- **ARP held + K3: the span**: `1` octave (the chord) or `2` (the chord, then again an octave
  up). A change of order or span keeps the note that sounds and goes on from it in the new
  cycle; a change of rate restarts the step's count.
- **ARP held + K4** does nothing. While ARP is held the knob row is ARP's page (RATE, ORDER,
  SPAN), a turned knob's label reversed for a second as on the TONE page.
- **Switched on with keys held,** their notes become the cycle, on the voice of the oldest (its
  gate kept); the others are released. **Switched off with keys held,** each held note gets a
  voice again (a new attack), as if played again in the order played.
- **Per preset:** the arpeggio's settings, on or off with them, are edits of the preset's
  ([Presets](#presets)): PRESETS away and back keeps them, they show the preset's `*`, and EDIT
  + PRESETS, or a MIDI program change, loads the factory's (off). Like the other presets' edits
  they are not saved with the settings: the arpeggio is off at power-on.
- **MIDI:** notes held over MIDI arpeggiate as the keys do, with them; up to eight notes held
  (a ninth drops the oldest). CC 27 switches it (on from 64), CC 28 sets the rate (0..127 over
  the nine rates), CC 29 the order and CC 30 the span (2 octaves from 64): [midi.md](midi.md),
  Chord arpeggio. The rate is a parameter of the map (NRPN 0/9: MIDI learn can move it to
  another CC, and MIDI out sends it); the other three are not, and MIDI out does not send them.

## Effect slots

Distortion, Modulation and FX run after the chip, in that order, in stereo
(`core/fx/fx_slots.h`; what each algorithm does: [decision record 0004](../decisions/0004-effect-algorithms.md)).

| Slot | Algorithms (ALGORITHM order) | Amount | A | B |
|---|---|---|---|---|
| Distortion | OFF, TAPE, OVERDRIVE, FUZZ, CRUSH, LO-FI | drive (CRUSH: bit depth; LO-FI: TV tone) | OVERDRIVE tone, FUZZ octave, CRUSH rate, LO-FI hum | OVERDRIVE bias, FUZZ starved bias, LO-FI noise |
| Modulation | OFF, CHORUS, FLANGER, PHASER, TREMOLO, AUTO-PAN, WOW | depth (AUTO-PAN width; WOW wow) | rate (WOW: flutter) | CHORUS ensemble, FLANGER and PHASER feedback, TREMOLO and AUTO-PAN shape |
| FX | OFF, DELAY, PING-PONG, REVERB, LUSH | DELAY feedback, REVERB and LUSH decay | DELAY time, REVERB and LUSH damping | DELAY damping, REVERB diffusion, LUSH bandwidth |

**The distortions hear a note at their own level.** They are made for a SID voice at a quarter
of full scale; the chip gives the slot about a quarter of that (SAW LEAD's A4 peaks at
-23 dBFS), so the Distortion slot lifts its input 12 dB (x4) and lowers its wet signal as much
again. Their Amount is a drive from the bottom of the knob to the top: TAPE saturates,
OVERDRIVE and FUZZ clip at about the level they started at, CRUSH's coarsest steps still play
the note, and LO-FI's hum and noise sit under it.

Mix is dry/wet. Every control is smoothed, and changing algorithm crossfades through
the dry sound (slots take turns, so a full change takes up to ~150 ms). Everything is off
by default; saved slot settings are restored at power-on.

**An algorithm picked from the panel starts from a musical setting** (ALGORITHM on LIVE's slot
pages, on LAB's FX page and on CHIP's slot line), so it is heard at once. The slot takes the algorithm's four values when it
is still silent (Amount and Mix 0) or still at the values of the algorithm it has (untouched
since it was picked); a slot you have edited keeps your values. Stepping OFF, TAPE,
OVERDRIVE gives each its own start until you turn a control. MIDI never loads these: an
algorithm CC sets the algorithm alone.

| Slot | Algorithm | Amount | A | B | Mix |
|---|---|---|---|---|---|
| Distortion | TAPE | 80 | 0 | 0 | 127 |
| Distortion | OVERDRIVE | 52 | 64 | 32 | 127 |
| Distortion | FUZZ | 48 | 0 | 32 | 127 |
| Distortion | CRUSH | 64 | 32 | 0 | 127 |
| Distortion | LO-FI | 64 | 16 | 16 | 127 |
| Modulation | CHORUS | 64 | 32 | 0 | 64 |
| Modulation | FLANGER | 64 | 24 | 96 | 64 |
| Modulation | PHASER | 64 | 32 | 64 | 64 |
| Modulation | TREMOLO | 100 | 64 | 0 | 127 |
| Modulation | AUTO-PAN | 96 | 32 | 0 | 127 |
| Modulation | WOW | 48 | 32 | 0 | 127 |
| FX | DELAY | 48 | 64 | 48 | 40 |
| FX | PING-PONG | 48 | 64 | 48 | 40 |
| FX | REVERB | 72 | 48 | 80 | 40 |
| FX | LUSH | 80 | 48 | 96 | 40 |

Each changes a 220 Hz saw at half scale by at least -20 dB of its own level (the RMS of the
difference from the dry sound; the test `every_default_is_audible`).

### Knob curves

A knob whose ear is logarithmic turns through values even to the ear, not even in number: the
knob walks a list of positions, a detent each, rising with every detent. The positions only
choose which values a turn lands on: a stored value keeps its meaning, so presets, USER sounds
and songs sound as before. A value off the walk (a preset's, MIDI's, a sound saved before 1.1)
stays until the knob turns; the first detent then lands on the first position past it the way
you turned, never back. A CC lands on the same positions (0..127 reaches each one, and a value
sent out goes as its nearest position's CC); the NRPN keeps the full resolution. Checked by
`knob_curves.rs`: every detent moves, each step is within 0.5x..2x of the median one in what the
ear follows, and the first detent off the walk goes the way turned.

| Knob | Positions | Even in |
|---|---|---|
| K1 (cutoff), MASTER, LIVE's K3 and K4, CHIP's AGE, DAC, THUMP, BLEED | as before 1.1 (K1's walk above, MASTER's taper) | |
| LAB OSC PWM | 32: 0 and a square law to 2048 (2, 9, 19, 34 ... 2048) | the depth's square root |
| LAB OSC PWM HZ | 32: 0.05 Hz x 255^(i/31), 0.05 to 12.75 Hz (each 1.20 times the last) | pitch (log Hz) |
| LAB MOD VIB HZ | 24: 0.5 to 12.7 Hz (0.5, 0.6 ... 11.0, 12.7), geometric where 0.1 Hz allows | pitch |
| LAB MOD DEPTH | 32: 0, then 6 to 127 (+-4.7 to +-99 cents) | the swing's ratio |
| LAB MOD DELAY | 24: 0, then 4 to 127 ticks (40 ms to 1.27 s) | the delay's ratio |
| LAB FILTER LFO | 33, a detent each: no curve. Each is one of K1's detents, even in pitch, so each adds the same swing | |
| TUNE, ENVELOPE, RESO, VOICES, ARP RATE, the links | a value a detent (discrete) | |
| An effect slot's Amount, A, B and Mix (EDIT + K1-K4, CHIP's slot line, LAB FX) | 32 of 0..127 in one of three shapes, by algorithm and control (below) | what the control does |

The three shapes: **LIN**, even (4 a detent, three 5s mid-way); **LOG**, 0 then 5 to 127, each
about 1.11 times the last (+1 where that is finer: 5, 6 ... 14, 16, 18 ... 103, 114, 127): for
what is heard in dB or as a ratio; **EQP**, the equal-power curve 127 sin(pi/2 x i/31), fine
near the top. Each control's shape was chosen by measuring its response, rendered through the
effect slots where it is a level (`knob_curves.rs`):

| Slot | Algorithm | Amount | A | B | Mix |
|---|---|---|---|---|---|
| Distortion | TAPE | LIN (drive in dB) | - | - | LOG (the wet signal in dB) |
| Distortion | OVERDRIVE | LIN (Plaits' drive law, made for a linear knob) | LIN (tone, already log Hz) | LOG (the bias's harmonics in dB) | LOG |
| Distortion | FUZZ | LIN (1 + 99 a^2; its clip starts abruptly at a voice's level) | LOG (the octave in dB) | LOG (the starved bias in dB) | LOG |
| Distortion | CRUSH | LIN (bits) | EQP (the hold rate in log Hz: linear in Hz, so fine near the top) | - | LOG |
| Distortion | LO-FI | LIN (TV tone, log Hz) | LOG (hum in dB) | LOG (noise in dB) | LOG |
| Modulation | CHORUS | LOG (depth: the pitch swing's ratio) | LIN (rate, log Hz) | LOG (ensemble in dB) | LOG |
| Modulation | FLANGER | LOG (the sweep's octaves) | LIN (rate) | LIN (feedback, -0.9..0.9) | LOG |
| Modulation | PHASER | LOG (depth) | LIN (rate) | LIN (feedback's peak in dB) | LOG |
| Modulation | TREMOLO, AUTO-PAN | LOG (the modulation in dB) | LIN (rate) | LIN (shape) | LOG |
| Modulation | WOW | LOG (wow, cents) | LOG (flutter, cents) | - | LOG |
| FX | DELAY, PING-PONG | LOG (each echo's level in dB) | LIN (time, log ms) | LIN (damping, log Hz) | LOG |
| FX | REVERB, LUSH | LIN (decay: the rendered RT60's log) | LIN (damping, log Hz) | LIN (diffusion, bandwidth) | LOG |

OFF's controls are LIN with a LOG Mix. FUZZ's and OVERDRIVE's drive stay linear: no shape of the
three makes their laws even (OVERDRIVE's rise is in the top half by design, FUZZ's clip starts
abruptly at a SID voice's level), so the ear check decides (docs/hardware-test.md).

## Chip character

On the panel they are the CHIP view's ([above](#chip)): ALGORITHM steps the profile and K1..K4
turn the four controls. The chip's profile and its four character controls (`core/sid/sid_character.h`; sources, definitions
and measurements: [decision record 0006](../decisions/0006-chip-profiles.md)):

| Control | CC | NRPN | Values |
|---|---|---|---|
| Profile | 85 | 2/0 | 0 6581 R2, 1 6581 R3, 2 6581 R4AR (power-on with the 6581), 3 8580 R5, 4 worn 6581 (artistic), 5..12 USER 1..8 (an empty slot does nothing) |
| Age/heat | 86 | 2/1 | 0..127: the filter drifts darker, the 6581's non-linearity rises |
| DAC sloppiness | 87 | 2/2 | 0..127: a worn chip's grit, on every sound: the chip's output through a worn converter, a noise that rides on the signal (as rough on a quiet note as on a loud one) and a bowed curve that squeezes the peaks and makes a chord's notes beat; under it, worn voice DACs: bit errors, a more kinked ladder and more leakage (triangles get grit, a quiet voice's level steps as its envelope moves). The grit rises fastest over the first detents and keeps rising to the top; a turn reaches its new amount within a second. A released voice still whispers, with BLEED above 0 |
| Output thump | 89 | 2/3 | 0..127: a thump at each note's start, as the 6581's voice DC jumps when its envelope attacks (a slow attack hardly thumps, a retrigger high in the envelope less), and at a volume change, as its operating point steps. Only note starts change: a held note sounds the same, at the same level. The thump is added last, after the effects, into the room the sound leaves, so it never clips, on either chip or both |
| Filter bleed | 90 | 2/4 | 0..127: the voices routed into the filter leak past it, unfiltered, up to half: a closed filter lets the bright, dry sound through; on the 6581, whose filter inverts, an open one gets thinner and quieter instead. Voices not routed into the filter are untouched. Above 0 a released voice's DAC leak is kept as well (below) |

DAC, thump and bleed follow a perceptual curve: the first detents are subtle, the middle (64)
gives about 29 % of the full effect, the top is obvious. Age is linear.

A profile is a chip and a model: changing it resets the chip (held notes attack again on the
new chip, as at a model change), and the model follows it. The model (CC 25) selects
the 8580 R5, or goes back to the last 6581 profile chosen. The four controls change the
playing chip without a reset, and glide there rather than jump, so they don't click: from
the next 10 ms tick, age takes 0.32 s from 0 to 127, the thump 0.44 s, the bleed 1.74 s, the
DACs 2.61 s (the curved controls slower where a detent changes more). A
profile applies from the next tick: the new chip is prepared in the background while the old
one plays on, and swaps in once it is whole, 70 to 110 ms later (the first 8580 after
power-on about 150 ms; the CHIP view and the toast show the choice at once). Changes faster
than that, a profile every 70 ms or less, restart the preparation each time: the chip swaps
once they stop. All of them keep the last value received and
survive preset and model changes. Every control at 0 is the profile as reSIDfp has it (the
worn 6581 aside, which goes beyond reSIDfp on purpose).

**The tail after notes:** the voice DACs leak a faint tone (about -50 dBFS) through a
released voice's envelope. With the bleed at 0 (the default) the output is faded to silence over
3 ms once every voice's envelope has ended and stayed ended for about 46 ms, and stays exactly
silent until the next note: the tail ends about 50 ms after the release's end. The sound itself
is untouched (the stage mutes the block the chips produce), and notes closer than 46 ms play as
they always did. Any bleed above 0 keeps the leak, a deliberate part of the sound.

**The MASTER pot** is a digital gain on the final stereo output, after both chips and the
effect slots, so it scales everything that plays: the keys, a song on either chip and the UI
sounds. Full is exactly the chips' output (the stage does nothing); 0 is silence; between,
the gain follows an audio taper (-60 dB just above 0, rising 0.94 dB per 16 steps of the pot to
0 dB at full: even steps of dB, where a linear gain would put its whole travel in the top
6 dB) and a change ramps over one 2.9 ms block, so turning it never zippers. The chips' own volume registers keep their musical
meaning: live leaves $D418's volume at 15, and a song's fades and 6581 volume digi trick
play relative to MASTER. (Until this fix MASTER set the chip's volume register in 15 steps,
which a song's own writes overrode, so a playing song ignored it, and with output thump
above 0 each step thumped. MASTER no longer thumps, whatever the thump.) The gain differs from
the old register's 15 steps by the taper: the register's steps were linear in gain.

## MIDI

Notes on every channel by default (MIDI's mode OMNI: [the MIDI page](#the-midi-page) can
give the instrument one channel and chip A's voices channels of their own); program change
0..3 selects the preset, 16..31 a kept USER sound. Bank select (CC 0 and 32) makes program changes pick songs (bank 1)
or the chip's profile (bank 2): [midi.md](midi.md), Program change and banks. A program change loads
the preset's cutoff, resonance, pulse width and SID settings (waveform, ring, sync, the
envelope, filter routing and mode) and expression settings over any edits, even when it
selects the preset already playing; volume, octave, chip, envelope mode, effects and a bend
range set by RPN 0 are kept. Every parameter has an NRPN, and all but the bend range and the
expression targets a CC: the map, generated from the code, is [midi.md](midi.md). LAB's cards
that are no parameter (FILTER ENV, LAYERS, TABLE) have an NRPN each in group 7, numbered by card
(7/0..7/19, LFO's at 7/15..19), the card's position as the value, as if the card were turned there. The
numbers M1a and M1c set are kept: 1 the mod wheel (the vibrato depth; the pulse width
or the cutoff with the MIDI page's WHEEL), 7 volume, 71 resonance, 74 cutoff, and
the effect slots on 102..116 (Distortion 102..106, Modulation 107..111, FX 112..116:
algorithm, Amount, A, B, Mix). CC 27..30 are the [chord arpeggio](#chord-arpeggio)'s (on, rate,
order, span). CC 120 and 123 release every note. The chip model (CC 25,
NRPN 1/5) changes from the next 10 ms tick, to the last value received: its chip is
prepared in the background, a slice a tick, and swaps in when it is whole, so a stream of
changes never holds the instrument up; ALGORITHM on LIVE's TONE page asks for a change the same
way.

**Envelope: INSTANT / AUTHENTIC** (CC 26, NRPN 1/10; INSTANT by default, restored with the
settings). The real SID
has a quirk known as the ADSR delay bug. Each voice's envelope steps when a 15-bit rate
counter reaches the current rate's period, and only that match restarts the counter: a
gate change does not. If a note starts while the counter is already past the attack's
(shorter) period, the counter has to run all the way round first: up to 32767 chip
cycles, about 33 ms, before the attack's first step. The factory presets release slower
than they attack (SAW LEAD: release 6, attack 0), so with the chip's behaviour about 97%
of the notes you play start 33 ms late, and the rest at once. A note-off meets the same
delay when the release is faster than the decay before it: about 73% of note-offs on SAW
LEAD (decay 9, release 6), 80% on SYNC LEAD and 32% on PWM BASS hold the note at its
sustain level for up to 33 ms more, so a staccato note comes out 33 ms long at random.
That is the chip, and reSIDfp behaves the same way. C64 music works around it with a
"hard restart" (setting the rates to 0 a few frames before each note), which a player at
a keyboard cannot do.

- **INSTANT** (0, the default for the live instrument): each gate edge also restarts the
  rate counter, so a note's attack, and its release at the note-off, take their first
  step within one rate period and 3 chip cycles: 12 cycles at attack 0, 270 at release 6.
  The sound is otherwise the chip's: the same envelope, rates, exponential release curve
  and DACs. This is the departure from the chip, behind a setting, because a live
  instrument that is late on most notes, and on most note-offs, is hard to play.
- **AUTHENTIC** (1): the chip's behaviour, bit for bit as reSIDfp. Use it to hear or
  test the real timing.

A change counts from the next gate edge: a sounding note keeps the attack it had, and its
release follows the new setting. The setting
is the instrument's, not the preset's: program changes and the chip model keep it. Song
and `.sid` playback (M2, M3) will default to AUTHENTIC: their music was written for the
chip and handles the delay itself, with hard restarts, so its timing is part of how it
sounds. The measured latencies are in
[decision record 0005](../decisions/0005-midi-note-timing.md).

**MIDI out (USB only):** what you change on the panel goes out over USB on channel 1, so
a DAW can record it as automation: each knob, MASTER, FX and the effect-slot controls as
the parameter's CC (above) (K4 is the release, CC 72), and PRESETS as a program change. At most one message per parameter
every 10 ms, with its latest value. A change that came in over MIDI (TRS or USB) is never
sent back, so recording with the DAW's MIDI thru on does not loop, and TRS input is not
passed on to USB. The channel and 14-bit NRPNs for cutoff, pulse width and volume are
build options for now: [midi.md](midi.md), Output.

**SysEx transfers:** [protocol version 1](sysex.md) provides inquiry, the store
directory, named files, current-song dumps and GTI5 instruments. Replies use USB
only; TRS accepts paced uploads without replies. PUT claims its space before
acknowledging. With today's no-window flash configuration, PUT uses explicit
SAVE-style program holds and the existing mute/ramp; validated windows make it
hold-free. While a song plays or a computer records the USB audio there are no holds:
the upload waits for quiet, the toast says `UPLOAD WAITS FOR QUIET` (every two seconds,
a minute at most, then BUSY), and it goes on once the song stops ([sysex.md](sysex.md#waiting-for-quiet)).
While only the keys sound, the holds come 250 ms apart. RECEIVING is followed by SAVED or a refusal toast. A transfer never
enables refill erases, and partial uploads do not replace files. Instrument
transfers need the transport stopped; import blocks seeks/audition while it owns the
model, and requires a fresh PLAY afterward. Song import refuses unsaved changes.
Use SAVE AS to name an imported song before another current-song upload; the
private rollback cache stays pinned meanwhile, with **SAVE AS FIRST** on refusal.
USB output and hold-free flash operation still require their hardware checks.

An algorithm CC picks the algorithm in order (above) by dividing 0..127 evenly
among the slot's algorithms: for the FX slot's five, 0..25 OFF, 26..51 DELAY, 52..76
PING-PONG, 77..102 REVERB, 103..127 LUSH. A control CC (0..127) lands on the 32 positions of
the control's [curve](#knob-curves) by the slot's algorithm now, position round(CC x 31 / 127);
its NRPN sets any value 0..127.

## Settings and STORE

Settings load at power-on: KEYS, SOUNDS, TRACKER ROWS, THEME, SPREAD, SID MODEL, the preset and its edits, the keys' chip
model, profile and character, the effect slots, envelope mode, MIDI-learn bindings and the
last firmware version booted. The last song comes back too, stopped, with the keys' sound and
effect slots left as the settings have them (SONG's LOAD brings the song's own). Missing or
unreadable settings use the defaults. Octave,
held notes, controllers and the view on screen are not restored; volume follows MASTER.

Changes are saved in the background **5 s after the last change to a persisted value**,
without a toast. A busy store waits; background saves never force audible gaps. With the
current flash timing limits, programs as well as erases wait for quiet. Stop playing and
let release tails fade before powering off, or use SAVE and wait for its completion toast.

SETTINGS' **STORE** item, immediately after ROWS, shows free space outside the store's
reserve pool in kilobytes (for example, **STORE 193K**), **FOREIGN** or **NEWER**. FOREIGN means
the region contains data SIDOU does not own; NEWER means it is a newer SIDOU version's store
(after a downgrade: install that version again to keep its songs). Either is left untouched,
and settings cannot persist.

On FOREIGN or NEWER, press **SAVE**: the item says **FORMAT?**, and the popup **WIPE STORE?**
over **SAVE AGAIN**. Press **SAVE** again, without leaving the item, to confirm. ALGORITHM only
reads the item (the popup says FOREIGN or NEWER SIDOU) and never asks nor confirms, so a fast
spin of ALGORITHM cannot format. Moving SETTINGS' cursor or leaving SETTINGS (HOME) cancels the
question. **Formatting destroys the other firmware's data in the store**, erases
all 73 sectors and can interrupt the sound. STORE shows **ERASE n**, then the toast
**STORE FORMATTED**. Current settings are then saved when the store can take them. Formatting
is never automatic; ALGORITHM does not format a SIDOU store.

SETTINGS' **SID MODEL** decides the chips a `.sid` tune plays on ([SIDS and NOW PLAYING](#sids-and-now-playing)):
**AUTO** (the default) plays a tune whose header names a model on reSIDfp's profile of it (the
6581 R4AR or the 8580 R5, at character 0), and one that says "unknown" or "both" on the keys'
setup; **KEYS** plays every tune on the keys' setup (the chip, profile and character the keys
have). ALGORITHM clockwise is KEYS, counter-clockwise AUTO; it counts from the next tune that
loads (or restarts), and is saved with the settings (schema 7).

After RESET come **BLUETOOTH** and **USB**, the last item. **BLUETOOTH** is **OFF** (the default), **ON** or
**KEYBOARD**, a detent of ALGORITHM a step (clockwise toward KEYBOARD); the popup reads
BLUETOOTH and the mode. With BLUETOOTH OFF the radio never starts; ON or KEYBOARD starts it, 3 s
after power-on at the earliest. One Bluetooth link at a time.

- **ON**: SIDOU advertises as `SIDOU XXXX` for a Mac, an iPad or a phone to connect to
  (Bluetooth MIDI). OFF stops advertising and drops a link (held notes are released).
- **KEYBOARD**: SIDOU connects out to a Bluetooth MIDI keyboard or controller and is not
  visible to computers (a computer's link drops when KEYBOARD is chosen). The row says where it
  is: **KEYBOARD NONE** (none picked yet), **LOOKING** (picked, not connected: SIDOU waits for
  it to advertise and connects, however long that takes), the keyboard's name (connected, cut
  to fit), or **NEEDS PAIRING** (the pairing failed: SIDOU stops trying until a keyboard is
  picked in DEVICES, the mode changes or the power is cycled).
- **Pairing**: a keyboard that asks for security is paired as SIDOU connects (Just Works:
  nothing to confirm), and the bond is kept with the keyboard, so later links (after LOST, after
  a power cycle) are encrypted with it and need no pairing. One that needs a passkey gets one: the
  toast **PASSKEY** and six digits stays up to 30 seconds while the keyboard's user types them. A
  keyboard that no longer knows the bond is paired again once; a keyboard picked in DEVICES
  starts with no bond, and pairs afresh if it asks.
- **DEVICES**: **SAVE** on the row while it is KEYBOARD opens it. It lists up to 8 nearby
  devices that advertise Bluetooth MIDI, in the order they were first heard, each with its name
  (cut to 10 characters; a device without one shows `MIDI` and the last four hex digits of its
  address) and three signal bars, strongest relative to the others. It scans while it is open
  (any keyboard connected is let go for it): **SCANNING** until a device is heard, **NO
  KEYBOARDS FOUND** after 8 seconds of nothing. SELECT or ALGORITHM moves; **SAVE** connects to
  the chosen one, remembers it and goes back to SETTINGS (an empty list: SAVE scans again);
  **HOME** goes back with nothing changed.
- **Playing**: the keyboard is one more MIDI input, through the same parser and routing as USB
  and TRS (channels, MIDI learn, the clock).
- **Toasts**: **KEYBOARD** and its name when it connects, **KEYBOARD LOST** when the link goes
  (held notes are released and SIDOU looks for it again), **PASSKEY** and six digits while a
  pairing waits for them, **NEEDS PAIRING** when the pairing fails.

The mode, the remembered keyboard, its bond and SIDOU's Bluetooth address are kept in the store
(key `0x10A`) two seconds after a change, so a computer finds the same SIDOU after a power cycle and,
with KEYBOARD, SIDOU looks for its keyboard after power-on until it connects. A setting kept by
1.11 reads with its keyboard and no bond; one kept by 1.9 or 1.10 as OFF or ON with no keyboard.

**USB** is **COMPUTER** (always at power-on) or **KEYBOARD**, a detent of ALGORITHM (clockwise
KEYBOARD, counter-clockwise COMPUTER); the popup reads USB and the mode. It is never saved: every
power-on starts as COMPUTER, so the installer always finds the FM-1.

- **COMPUTER**: the FM-1 is a computer's USB device: USB-MIDI, the USB audio input, the
  Library, Live Link and installs.
- **KEYBOARD**: the USB port hosts a class-compliant USB-MIDI keyboard, controller or synth,
  through a USB-C OTG adapter (USB-C plug, USB-A socket), directly or behind one USB-A hub. The
  FM-1 does not power the port: an adapter with a charging socket, or a keyboard on batteries. A
  USB-C dock or hub on a USB-C to USB-C cable does not work (it waits for a laptop's USB-C
  negotiation). Experimental: not yet proven with a keyboard on a real FM-1 (hardware-test §47). There is no computer meanwhile (no USB audio, USB-MIDI, Library or install
  over USB); turn back to COMPUTER and the computer finds the FM-1 within about two seconds.
- **Playing**: the device is one more MIDI input, through the same parser and routing as USB from
  a computer, TRS and Bluetooth (channels, MIDI learn, the clock). Its SysEx is ignored; nothing is
  sent to it.
- **Toasts**: **USB** and the device's name when it connects (**USB MIDI DEVICE** if it has no
  name), **NO MIDI DEVICE** for one that is not USB-MIDI (a stick, a mouse; unplug it, or plug a
  keyboard into the hub), **LOW SPEED USB** for a low-speed device, which the host does not take,
  and **USB LOST** when it goes (held notes are released; plug it back in and it connects again).
- While a device connects, the screen and the panel pause, a few seconds at most behind a hub;
  the sound and a playing song do not.

SETTINGS' **RESET** puts everything that is not a song back to factory: every
preset's edits (not only the playing one's: EDIT held + PRESETS does one), and every setting
that is saved (KEYS, SOUNDS, TRACKER ROWS, THEME, SPREAD, SID MODEL, the playing preset, the chip
model, profile and character, the EXPERT overrides, the effect slots, and the envelope mode).
**Songs, USER chip profiles and MIDI learn mappings stay**, and so does the last song that boots. Press **SAVE**: the item says **RESET?** and the popup **SAVE
AGAIN** under the name **RESET ALL?** (the question: reset all sounds and settings?). Then
press **SAVE** again, without leaving the item, to do it: the settings are saved at once and the
toast says **RESET AND SAVED** (**RESET AND SAVED (GAPS)** when the save had to be forced). ALGORITHM does nothing on RESET, and
moving SETTINGS' cursor or leaving SETTINGS (HOME) cancels it with nothing written. REC QUANTISE and
the MIDI page's setup are RAM-only and are not part of it.

## SONG

In STEP, TRACKER and its ORDER, INSTR and TABLE pages, a clean SAVE release saves
the loaded song, not the global settings. An unnamed song opens SAVE AS. Unchanged
songs report **SONG SAVED** without rewriting flash. From an accepted SAVE until
completion, including a wait for the store, the header shows **SAVING** and new
song edits are refused with the same toast. Already queued edits finish first;
playback, mute, solo and jam continue. Songs are not autosaved.

The menu's **SONG** item opens the song-file actions. On each of its pages **SAVE is the OK**,
as in the menu: it opens the highlighted action or chooses the highlighted file; ALGORITHM
clockwise does the same, and HOME goes back a page. **A confirmation** (DISCARD UNSAVED SONG? on
LOAD and NEW, DELETE SONG? with the file's name) has no choice to turn to: it says **SAVE AGAIN**
in the alert colour, a SAVE on that page does it and HOME goes back a page. SELECT and ALGORITHM
do nothing there, so the SAVE or the turn that opened the question never answers it, and a spun
encoder cannot discard or delete a song.

- **LOAD** lists the built-in **SIDOU LOOP** first (in the firmware, marked
  built-in by a dot after its name: `SIDOU LOOP ·`), then the store's songs, at 2×
  eight a page. Loading stops the transport. Unsaved changes require confirmation
  before they can be discarded, as for NEW. If a file is refused, its reason appears in a toast
  and the previous file is reloaded, stopped. The built-in loads as a file does but
  stays unnamed: SAVE AS (which offers its name) makes a store copy, and it is not
  in DELETE's list. A fresh install's LOAD so always has a song to load.
- **NEW** asks first when the song has unsaved changes (DISCARD UNSAVED SONG?, as LOAD does), then
  creates one subtune, three one-pattern orderlists and three 64-row
  patterns at tempo 6, with a pulse lead (instrument 01), a bass (02) and the **SID drum kit**
  (03-0A): KICK, SNARE, CL HAT, OP HAT, CLAP, TOM LO, TOM HI and RIM, plain GoatTracker
  instruments on the chip's own voices ([decision record 0009](../decisions/0009-drum-kit-and-digi-drums.md)),
  so a song made with them plays the same in GoatTracker. Each drum sounds one frame (20 ms)
  after its row, whatever the row's note. On STEP, PRESETS picks a lane's drum by name.
  Instruments 0B-0E are the **digi drums**, `DG KICK`, `DG SNARE`, `DG CLAP` and `DG HAT`:
  short 4-bit samples played through chip A's output as a C64 tune plays them through the
  6581's volume register, at the sample of their note, one at a time (a hit cuts the last);
  while one plays, its voice's own sound is muted. The song's `DIGI` chunk marks them
  ([song format](song-format.md#version-1-of-each-chunk)), which GoatTracker skips: there they
  play their chip-kit copies. A digi drum sounds the same whichever model chip A is (as a 6581,
  or an 8580 with the "digi boost"), goes through the effect slots, and plays in the middle of
  CHIP SPREAD's stereo. A note of another instrument right after a digi drum on the same voice
  starts a few milliseconds late (the voice's mute is the main loop's).
- **SAVE AS** edits an upper-case filename of up to 16 characters: SELECT moves
  the cursor and ALGORITHM steps its character. The page's save action commits it.
- **DELETE** requires confirmation before removing a file.

The last song loads stopped at power-on. A device song must fit both the content
arena and the **65,536-byte saved-file limit**, including its trailer. An edit
that would cross the latter limit reports **SONG FULL** and changes nothing.

MIDI bank 1 program `n` loads the store's zero-based `n`-th song in name order,
stopped. Other file types and private MIDI staging files do not count. Lookup and
loading are asynchronous;
transport requests during a load are not queued for the new song. An out-of-range
program keeps the current song. Unsaved changes refuse MIDI recall with
**SAVE YOUR SONG FIRST**; save or discard them through SONG before recalling.
The loaded song restores its MIDI mode/options and rows per beat. A file without
a MIDI chunk retains the current MIDI setup; CLOCK, CLOCK OUT and ASID OUT remain global.
Recall is limited to programs 0..127 and does not queue behind an active file
operation. A new program can replace a pending directory lookup before loading
starts.

ABOUT plays its original tune only when the loaded song is stopped and clean.
Closing ABOUT restores that song, stopped, and the song views as they were (their
cursors, the instrument, STEP's lanes). With unsaved changes the music is
silent and the scroller says **SAVE YOUR SONG FOR MUSIC**. While ABOUT's tune is
the song, SEQ and the menu's TRACKER do not open the song views (the toast **LEAVE
ABOUT FIRST**, or **LOADING** while its close reads the song back), so nothing edits
ABOUT's tune.

## SIDS and NOW PLAYING

The menu's **SIDS** (after SONG) is the store's PSID `.sid` tunes (M3: SIDOU's own 6502 plays them
on the chips; [the manual](../manual/sid-tunes.md) says how a tune gets there). `app/sid_view.h`.

| Control | In the browser (SIDS) | In NOW PLAYING |
|---|---|---|
| **SELECT** | moves through the tunes, eight a page at 2× by their store names (a longer one ends in an arrow); past the eighth the next page, before the first the one before | nothing |
| **ALGORITHM** clockwise, or **SAVE** | plays the highlighted tune from its start song and opens NOW PLAYING; on the tune that is loaded, opens NOW PLAYING as it is | turned either way: the song before or after (clamped at 1 and the last), which plays from its init |
| **K1**, **K2** | (LIVE's knobs) | while the tune plays or is paused: bends its filter cutoff, 32 a detent within -1024..+1024 (`TWEAK` / `CUT +96`, a bar), and its resonance within -15..+15 (`RESO -2`); on the chip the cutoff's high byte moves by a detent's 4, its low three bits stay the tune's, and both clamp at the register's ends |
| **K3**, **K4** | (LIVE's knobs) | K3 picks the voice K4 acts on (`VOICE 2`); K4 its waveform: `TUNE'S` (the tune's own), `TRI`, `SAW`, `PUL`, `NOI`, replacing the control register's waveform bits on every write while the tune's gate, sync, ring and test bits stay (`V2 SAW`); on a 2SID tune the voice of both chips |
| **PLAY** | (as in NOW PLAYING while a tune is loaded) | stops a playing or paused tune (its block fades); plays a stopped one's song from init |
| **EDIT held + PLAY** | (as in NOW PLAYING) | pauses (its block fades; the 6502 and chip A stand still) and resumes; on a stopped tune, plays it |
| **GLO held + note key 1-3 / 4-6** | | mutes / solos the tune's voices, as for a song: on the chip (the tune keeps every write), and on voice 1-3 of both chips for a 2SID tune. They are the tune's: a tune starts with every voice on, and when it ends for good the song comes back with its own mutes and solos |
| **REC** | | asks which voice to lift; note key 1, 2 or 3 answers and LAB opens with its sound ([below](#lift-a-sound)); REC again cancels the question or the wait |
| **HOME** | back to the menu; with the tune stopped (or failed) it ends for good there, and the song comes back from the store | back to the browser, the tune playing on; with the lift's question or wait up, cancels it and stays |

An empty store says **NO TUNES: SEE MANUAL**. The loaded tune keeps its place in the browser:
a play mark at its left while it plays, a square while it is paused or stopped. The tune plays
on whatever view shows: HOME leaves NOW PLAYING and the browser with it playing, and LIVE,
SCENE and STATUS follow it. **PLAY in another view** stops a playing tune, and gives a stopped
one up for the song (it ends for good, so the next PLAY is the song's); with no tune loaded PLAY
is the song's, as always.

**Before a tune takes the song's memory**: the song and a tune share it, so a tune loaded over
a song with unsaved edits of its own (patterns, orders, tables, instruments, the song's settings;
an unsaved NEW) asks first, as SONG's LOAD does: **DISCARD UNSAVED SONG?**, the song's name
(SIDOU LOOP for the built-in loop, NEW SONG for one never named) and **SAVE AGAIN** in the
alert colour. **SAVE** discards the changes and plays the tune; **HOME** goes back to the list
with the song untouched (to keep it, save it and choose the tune again). SELECT and ALGORITHM
do nothing on the question, so neither the SAVE nor the turn that asked it answers it. When the tune ends for good, the song comes
back from the store (the last one opened, by name), stopped. The keys' sound (a PRESETS change,
a knob on LIVE, a LAB edit), their effect slots, MIDI and chip A's setup are not in the song's
memory: a change to them asks nothing, and they stay as they are when the song comes back (the
song's SAVE still writes them into its file, and LOAD and NEW still ask before replacing them).

**NOW PLAYING** shows the tune's title at 2× on two lines (broken at a space), its author and
released at 1×, **SONG 2/5**, the time since the song started and its state (PLAYING,
PAUSED, STOPPED, FAILED, LOADING), PAL or NTSC and each chip's model (as SID MODEL gives it,
in SETTINGS), **2SID** for a tune of two chips, **3SID: 3RD SILENT** for one of three (the third's
writes are dropped), **TWEAKED** at 1× and what K1-K4 bend at 2× (**CUT RES WAVE**, each in
its place) while any tweak is on, the three voices with GLO's mutes and solos (as TRACKER's header: the voice's
colour, dark grey while silent, reversed while soloed, MUT and SOL) and chip A's envelopes as
bars, and the overruns (play calls that ran past their frame) and late writes when not zero.

While a tune plays: a 1SID tune takes chip A and the keys play chip B, KEYS A acting as AUTO
(no voice can be taken from a tune); a 2SID tune takes chip B too, and the keys and UI sounds
are silent (`KEYS OFF: 2SID TUNE`, once). The CHIP view's A tab changes the tune's chip A.
**MIDI** (TRS and USB): **start** restarts its song from init, **stop** holds it where it is
(paused), **continue** goes on (a stopped tune: from init); clock, song position, song select
and program change are ignored, and clock out sends nothing (a PSID has no tempo); CLOCK OFF
ignores the transport, as for a song. **STATUS** shows the 6502's rows on its first page, in the sound's
knobs' place: its state, cycles a second, `CPU` (the share of the CPU the 6502's slices took
over the last second, to a tenth of a percent, and the 24 MHz ticks a thousand 6502 cycles took:
`3.2% 412T/KC`; `--` while nothing runs), overruns, late writes, the voice shadow (ON: OSC3 and
ENV3 read as on a C64) and a third SID's dropped writes.

Refusals are toasts: `RSID: NOT YET`, `MUS: NOT SUPPORTED`, `BROKEN .SID`, `TOO LONG`, `SID NOT
FOUND`, `SID: READ ERROR` (the file went while it loaded), `INIT TOO LONG`, `PLAY HUNG`,
`6502 JAM AT $xxxx`, `MIDI MODE HAS CHIP A` (MULTITIMBRAL and WHOLE-CHIP keep chip A).

### Lift a sound

**REC in NOW PLAYING** takes a voice's sound into LAB. While a tune plays, REC asks at 2×
**LIFT WHICH** / **VOICE? 1 2 3**, with `KEY 1-3 PICKS  HOME: CANCEL` under it, and note keys
1, 2 and 3 light up. The voice lanes and their bars stay on screen, so the voice that carries the
lead is in sight. ALGORITHM does nothing while it asks; REC again or HOME takes the question
away and changes nothing. With the tune paused or stopped REC says `LIFT: PLAY THE TUNE` and asks
nothing. The question's card is **LIFT**.

**Note key 1, 2 or 3** picks the voice (the key does not sound). SIDOU keeps the registers of the
tune's last 64 play calls (1.28 s of a PAL 1SID tune, 0.64 s of a 2SID tune's two chips), so the
voice's most recent note is taken at once: from its gate-on to its gate-off, the next note or a
second (50 calls), whichever comes first. A note still sounding is followed to its end
(**LIFTING V2** meanwhile). A voice with no note in those calls says **WAITING FOR V2** at 2×,
with `REC OR HOME: CANCEL`, and its next note is taken. In a 2SID tune the voice is either chip's,
whichever started the more recent note (in the same call, chip A's).

**LAB opens** with the sound, named **LIFTED V2**, decoded as [a pulled
instrument](#pull-an-instrument-into-lab) is: waveform, ADSR, pulse width and PWM, filter,
vibrato. The toast says what LAB could only approximate (`LIFTED V2 ~SWEEP`). The keys play it,
every page edits it, and EDIT + LFO gives the sound before it back. It is a new sound, so a
USER sound that played before is left as it was: **SAVE** keeps it in the next free USER slot
under its name (`KEPT AS U02 LIFTED V2`), **EDIT + SAVE** names it first. **HOME** goes back to
NOW PLAYING with the tune as it was. LAB takes the menu's place in the views behind it, so HOME
from NOW PLAYING then goes to the browser and on to LIVE. A 2SID tune's keys are off, so LAB is
silent until the tune stops.

Refusals: `DIGI: CAN'T LIFT` (samples played through the registers) and `LIFT: NOTE TOO SHORT`
(the gate went off in the note's first call). Nothing goes to the store. A `LIFTED SOUND` file
already there is a GTI5 instrument (type 3) like any other: SysEx DIR lists it and GET reads it.

## SAVE

A plain SAVE acts on **release**, not on the initial press. Turning any encoder or pressing
another button while SAVE is down prevents that release from saving.

| Gesture | Result |
|---|---|
| SAVE pressed and released, no encoder turned or other button pressed while down | saves the song in a song view (above); in the menu opens the item under the selection (its OK; nothing on a value item), and on SETTINGS asks on STORE (a foreign store's format) or RESET, a second SAVE does it, and does nothing else (the settings save themselves 5 s after a change); elsewhere saves settings now, skipping the 5 s debounce; **SAVED** when committed |
| the same, on the CHIP view's chip focus with a USER slot as the save target, or applied | stores the tab's profile and controls into that slot ([USER profiles](#chip)); **OVERWRITE USER 3?** first when it holds one, then **SAVED TO USER 3** |
| SAVE held + K1..K4, with or without EDIT | opens MIDI LEARN on that knob's parameter on the turn, not the press; the parameter does not move and SAVE's release saves nothing |
| Another knob turned while the learn frame waits, SAVE held or not | picks that knob's parameter instead |
| CC received while the frame waits | learns it, closes the frame and applies its value; **LEARNED CC 21 → CUTOFF** |
| SAVE pressed and released again in the learn frame | forgets the picked parameter's binding and closes: **CUTOFF: CC 21 FORGOTTEN**; with none, **CUTOFF: NO CC** and the frame stays |
| SAVE held + HOME in the learn frame | asks **CLEAR ALL MAPPINGS?**; release SAVE, then press and release it again to confirm: **MIDI LEARN CLEARED**; HOME or 10 s without a step keeps the mappings |
| HOME without SAVE held, or 10 s without a step in the learn frame | cancels and closes the frame; HOME opens nothing else |
| SAVE held + HOME outside the learn frame | consumes HOME without opening the menu; SAVE's release saves nothing |
| SAVE held + any other button | that button acts as usual; SAVE's release saves nothing |
| SAVE pressed during the boot | skips it only; its release saves nothing |

An explicit save waiting for 2 s may force short held flash operations, with gaps in the
audio; completion then says **SAVED (GAPS)**. Background saves never do this. With SOUNDS on,
a completed explicit save plays the drive chunk. A foreign store refuses it with
**STORE FOREIGN: NOT SAVED**; a flash error, or a flash part the store does not know, with
**STORE ERROR: NOT SAVED** (and a song's SAVE with **SONG: SAVE FAILED**). Song saves report **SONG SAVED** or **SONG SAVED (GAPS)**;
on CHIP, SAVE stores a USER slot as above, and settings otherwise.

## The MIDI page

From the menu (HOME, MIDI): MIDI's mode and its options, a menu like the main one (SELECT
moves the cursor, ALGORITHM changes the value under it, HOME goes back). The modes are in
[midi.md](midi.md), Modes; the clock in Clock and transport. A change of MODE or CHANNEL
releases what MIDI was playing. The page's setup stays in RAM and is not included in saved
settings, except WHEEL, which is kept with them; a song carries its own mode in its `MIDI` chunk.

MIDI follows STATUS in the large main menu. The options page shows six rows at 2×, like the
main menu; its title bar says which of the twelve items is selected (thirteen in WHOLE A), and it
scrolls to CLOCK, CLOCK OUT and ASID OUT. In MULTI the four CH rows take the places of OPTION, CHORD 2,
CHORD 3 and ARP RATE (WHOLE A's), so the page shows which channel plays which sound; in WHOLE A
one CH row, N's sound, follows CHANNEL. It opens in a cut, the title bar and the help first and then its lines two a frame
(four frames, 0.16 s: a frame of it stays within the page's `ui_poll` bound). Turning ALGORITHM
names the selected item
and its value in the large value popup; closing it restores the page underneath.

| Item | Values | What |
|---|---|---|
| MODE | LIVE, MULTI, WHOLE A, WHOLE B, OMNI (at power-on) | which channel plays what |
| CHANNEL | 1..16 (1) | N, the first channel: the instrument's in LIVE and WHOLE B, chip A's voice 1 in MULTI, chip A's in WHOLE A; N + 3 plays the instrument on chip B in MULTI and WHOLE A |
| CH*n* (MULTI, WHOLE A) | a sound | MULTI: four rows named by their channel (`CH1` to `CH4` with CHANNEL at 1): N, N + 1 and N + 2 show their part's sound and step it through the presets, the instrument's sound (a copy) and the kept USER sounds, as a program change does; N + 3 shows the instrument's sound and steps it as PRESETS does. WHOLE A: N's row alone, the sound of chip A's three voices, stepped the same way. The popup names the channel and the whole sound name |
| OPTION | POLY (default), CHORD, ARP | WHOLE A's: three-voice polyphony, the stored chord, the arpeggio on voice 1 |
| LEGATO | OFF (default), ON | MULTI and CHORD: the next note while one is held changes the pitch with no new attack |
| CHORD 2, CHORD 3 | +0..+24 (+4, +7) | the stored chord: semitones above the note on voices 2 and 3 |
| ARP RATE | CLOCK, 1..32 FR (3 FR) | frames an arpeggio step; CLOCK: every 16th of the MIDI clock |
| ROWS/BEAT | 1..16 (4) | the song's rows a beat, for following and sending the MIDI clock |
| WHEEL | VIBRATO (default), PULSE, CUTOFF | what the mod wheel (CC 1) moves: the vibrato depth (adds), the pulse width (sets it) or the cutoff (opens the filter); the same setting as NRPN 6/2, kept across power cycles with the other settings; a new target starts the wheel at 0 |
| CLOCK | AUTO (default), FOLLOW, OFF | AUTO: the song follows a MIDI clock and transport while one arrives, and carries on at the last tempo when it stops; FOLLOW: the same, but the song stops with the clock; OFF: the song on its own frames, MIDI's start and stop ignored |
| CLOCK OUT | OFF (default), ON | the song's clock out over USB, 24 a beat, with start, stop and continue, while no clock comes in |
| ASID OUT | OFF (at power-on), ON | the playing song's SID registers out over USB as ASID, for a box with a real SID ([midi.md](midi.md), ASID out) |

In MULTI and both WHOLE modes chip A belongs to MIDI, song or not, so the keys play
chip B as they do [while a song plays](#which-chip-the-keys-play). MULTI's three parts sound on
chip A, and WHOLE A's channel plays one sound on its three voices ([midi.md](midi.md), Modes;
[SIDOU from a DAW](../manual/daw.md)).

## MIDI learn

Any knob's parameter can follow a CC of your choice, from a controller on TRS or USB:

1. **Hold SAVE** (button 9) **and turn a knob.** A frame, MIDI LEARN, opens over the screen
   on the turn and names its parameter (CUTOFF
   &larr; SEND A CC) and does not move it. The knob is the parameter it turns on the panel, in
   the view under the frame: K1..K4 the cutoff, resonance, the sound's own control (the pulse width on
   PWM BASS, the decay on the saw and noise sounds) and the release; on a slot's page of LIVE, the
   slot's controls; on the CHIP view,
   K1..K4 its focused section's (AGE, DAC, THUMP, BLEED on the chip; a slot's Amount, A, B and
   Mix on a slot; SELECT moves the focus while the frame shows); with **EDIT held**, K1..K4
   the selected effect slot's Amount, A, B and Mix in any view (SCL first to pick the slot; it
   works while the frame shows). K3 on SYNC LEAD is the sync ratio, which has no CC; trying it
   shows RATIO: NO CC and opens no frame. K4 is the release, which has one (CC 72).
   Release SAVE once the frame opens: the frame keeps waiting and that release saves nothing.
2. **Send the CC** (move the controller's knob). The frame closes with LEARNED CC 21 &rarr;
   CUTOFF, the parameter jumps to the controller's value, and from then on follows it.

While the frame shows, the note keys, OCT-/OCT+, SCL and EDIT work as usual (ENV, LFO and FX
open nothing), and on
the CHIP view SELECT and ALGORITHM (K1..K4 then pick on the page the focus gives). Over the menu
and SCENE, SELECT and ALGORITHM do nothing while it shows.

- **Cancel:** HOME (it closes the frame and opens nothing), or 10 s without a step (each
  step restarts the time). A cancelled learn changes nothing.
- **Forget one:** hold SAVE and turn the knob, release SAVE, then press and release SAVE
  again instead of sending a CC: the parameter's learned CC is forgotten (CUTOFF: CC 21
  FORGOTTEN), and its own CC is its own
  again. The frame shows SAVE: FORGET CC 21 when there is one. With no binding, it says
  CUTOFF: NO CC and stays open.
- **Clear all:** with the frame open, hold SAVE and press HOME (CLEAR ALL MAPPINGS?),
  release SAVE, then press and release SAVE again: MIDI LEARN CLEARED. HOME without SAVE,
  or 10 s without a step, keeps them.

What learning means for MIDI in and out ([midi.md](midi.md), MIDI learn): a learned CC
works on every channel and on both ports, like the map; the parameter's own CC keeps
working; if the learned CC was another parameter's, it now moves the learned one only (the
other keeps its NRPN); learning a parameter again moves it to the new CC, and a CC learned
for another parameter moves to it. The panel's changes to a learned parameter go out over
USB on the learned CC. Bank select (0, 32), data entry and NRPN/RPN selection (6, 38,
96..101) and the channel mode messages (120..127) cannot be learned.

The mappings persist with the settings, including forget and clear-all changes: background
save after 5 s without another persisted change, or a plain SAVE after the frame closes.

**Why SAVE.** SAVE is about keeping what you set, which a mapping is. Its plain press and
release now saves settings; MIDI learn has moved to a knob turned while SAVE is held.
Opening the frame on the turn distinguishes learning from saving without a long-press
delay, and works with EDIT's effect-slot layer. The mappings are saved with the settings.
SAVE's id (9) follows the design's button order (FX SCL ENV LFO EDIT GLO HOME SAVE ...),
which matches the ids known so far (FX 2, SCL 3, ENV 4, EDIT 6, HOME 8); the hardware
checklist confirms it.

## Screen

**LIVE** is what the screen shows from power-on (the root view, `app/live_view.h`;
[the art page](../art/README.md#live) draws it): the preset's name at 2 times the font and, when
the octave is not 0, the octave at 2× in yellow on the right (`+1`, `-3`); three voice lanes, each
the voice's number at 2× in its colour (voice 1 light red, voice 2 cyan, voice 3 light green) with
the waveform under it, its oscilloscope drawn 2 pixels thick in the voice's colour, and its note
at 2× with the envelope stage (ATK, DEC, SUS, REL) under it; **the knob row, what K1..K4 turn, in
their left-to-right order**, under the page's name in yellow (`TONE`, which SELECT pages to the
slots'): CUTOFF (K1, yellow), RESO (K2, cyan), K3's own control (K3, light green: RATIO, PULSE or
DECAY, by the sound) and RELEASE (K4, light red), each label in the knob's readable
colour, its value at 2× (three characters at most: `980`, `7K2`, `12K`, `15`, `50%`, `-3`) with a bar
in the knob's colour and its name K1..K4 in the legend colour, a knob that just turned reversed
for a second ([above](#value-popup)); and a bottom band with the filter's mode at 2× and the
chip's model and profile (`CHIP 6581`, `R4AR`), the three effect slots' names across one row (the
selected one in reverse video) with the selected slot's algorithm at 2× under them, and VU meters
for each voice and for the left and right output after the effect slots. The scopes are flat and
dark grey at rest and draw each sounding voice's waveform, still while a note holds, over two to
four periods (more for higher notes). **EDIT held** turns the selected slot's four controls
on K1..K4 and the knob row says so: the page's name is the slot's (`DIST`) and the labels are
the controls' own names (`DRIVE`, `TONE`, `BIAS`, `MIX`; one the algorithm does not use is dim),
and the slot's algorithm at 2× in the band is in reverse video. **ARP held** shows ARP's page the
same way (RATE, ORDER, SPAN: `3F`, `UP`, `1`), and while the [chord arpeggio](#chord-arpeggio) is
on, a badge at 2× on rows 27-28 names it with its settings (`ARP 3F UP 1OCT`, ARP in yellow).

<a id="status-pages"></a>The **status screen** (STATUS in the menu) shows the numbers at 2×, on
four pages that **SELECT** turns (either way, round the four); the title bar's `1/4` says which. It
opens on the first page every time, as a help card does.

| Page | Shows |
|---|---|
| 1 | the sound's knobs, each with its bar: CUTOFF, RESO, PULSE and VOLUME. While a `.sid` tune is loaded, the 6502's rows instead: `6502` and its state, `CPU` (its share), `T/KC`, `LATE`, `OVERRUNS`, then `CYC/S` (cycles a second), `SHADOW` and `3RD SID` (see [SIDS and NOW PLAYING](#sids-and-now-playing)) |
| 2 | the chip (its model and the profile's word, `6581 CLASSIC`; with two chips a line each, KEYS marking the one the keys play), the preset and octave (`OCT +0`), and the held notes |
| 3 | under the effect slots DIST, MOD and FX each slot's algorithm and Mix (`>` marks the selected slot), then the selected slot's Amount, A and B |
| 4 | CORES, the FM-1's second core, which renders chip B beside a one-chip player (the song or the keys on chip B, a one-SID tune): `CORE 1` `RUNNING` or `OFF`, `WHY` it is off (`--` while it runs; `MISREAD`, `SELF-TEST`, `LATE`, `SILENT`, `FAULT`, or `BARRED` on the boots after one, until power-off), its `JOBS`, where `CHIP B` renders (`CORE 1` or `CORE 0`), and core 0's audio time as a share of a block, `AVG` over the last second and `WORST` since the last switch; the small print under it holds the register words. **ALGORITHM** moves chip B to the other core and back, to compare the two (the same sound; chip B is on core 1 again at the next start). **SAVE**, then **SAVE AGAIN**, restarts the FM-1 to try two cores again after a fallback; HOME or any other control backs out |

The version number sits after SIDOU in the title. On every page the bottom row, beside `READY.`,
shows the store's health when it is not clean: `STORE ERR 3` (flash operations that failed since
boot, up to 99), or with sectors retired for the session `RETIRED 2 ERR 3`. A healthy store shows
nothing there.

The menu (HOME) is drawn at 2 times the font, six items of the eleven at a time (the
selected one a line in reverse video; the title bar says which it is of how many, and an arrow
up or down when items are out of sight, and the list scrolls with SELECT). It holds the views
and the playing values: CHIP (the CHIP view, above), TRACKER (the song views), SCENE (the
generative pieces), SONG (the song-file actions), PRE (the preset), OCTAVE, SETTINGS, STATUS,
MIDI, CHARSET (the glyph sheet) and ABOUT. **SAVE opens the item under the selection** (the
menu's OK; ALGORITHM clockwise does too), and the help under the items says so (SAVE OPEN).
**SETTINGS** is a page like it of the set-and-forget settings: KEYS, SOUNDS, ROWS (TRACKER
ROWS), STORE, THEME, REC (REC QUANTISE), SPREAD and RESET; ALGORITHM changes them (its
help says ALG CHANGE) and HOME goes back to the menu. A line is 14 characters:
PRE, ROWS and STORE's kilobytes (`193K`, FOREIGN, NEWER, FORMAT?, `ERASE 20`) are short so that the
longest preset name (NOISE PERC) and value fit beside their labels; the
[popup](#value-popup) says the whole names. LIVE's scopes, TRACKER, CHIP, STATUS and ABOUT keep
the font's own size. A view opens with a wipe from the top and
closes with one from the bottom; CHIP, SCENE, and LIVE back from the menu, open behind a title
card instead, and cut in under it in bands. M2's STEP view will be the default then; for M1 LIVE is.

A change of octave or algorithm shows a toast on the bottom line for
1.5 s ("OCTAVE +1", "MOD CHORUS"), whatever made it: a button, the menu or MIDI. A change of the
selected effect slot (SCL, or SELECT on CHIP) shows the large [popup](#value-popup) naming the slot
and its effect (`MOD SLOT` over `CHORUS`, `FX SLOT` over `PING-PONG`; a slot with no effect says
`OFF`) on every view that does not show the slot itself; LIVE's band and LAB's FX page do, and say
nothing more. A chip change shows "CHIP 8580" and sweeps raster colours down the border.
