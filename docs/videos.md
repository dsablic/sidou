<!-- SPDX-FileCopyrightText: 2026 SIDOU contributors -->
<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Videos

SIDOU's how-to videos are made from the [recipes](recipes/): each recipe runs in fm1-emu, the
ergonomics harness captures every frame of the screen and the sound
([TESTING.md](../TESTING.md), "Reusing captures for the manual and for videos"), and
`tools/make-videos` turns the capture into a video. Every picture and every sound in them is
the firmware's own, played in the emulator; a recipe that stops working fails
`--check-recipes`, so a video cannot show something the firmware no longer does.

The songs the videos play (CHROME COMET, IRON RITE, NEON HIGHWAY, PAPER LANTERNS) go onto a real
FM-1 from the demo's [Songs page](https://dsablic.github.io/sidou/songs.html), over USB.

## Watch

All of them play on the [videos page](https://dsablic.github.io/sidou/videos.html); the MP4s are attached to the [v2.1.0 release](https://github.com/dsablic/sidou/releases/tag/v2.1.0) as `video-ID.mp4` (the name the videos page plays).

- [SIDOU in 80 seconds](https://dsablic.github.io/sidou/videos.html#sidou-intro)
- [What's new in 2.1](https://dsablic.github.io/sidou/videos.html#whats-new)
- [First sound](https://dsablic.github.io/sidou/videos.html#first-sound)
- [Shape a sound](https://dsablic.github.io/sidou/videos.html#shape-a-sound)
- [Shape a sound in LAB and keep it](https://dsablic.github.io/sidou/videos.html#shape-in-lab)
- [Send a LAB sound to the song](https://dsablic.github.io/sidou/videos.html#send-to-song)
- [Chord arpeggios](https://dsablic.github.io/sidou/videos.html#chord-arpeggio)
- [Add an effect](https://dsablic.github.io/sidou/videos.html#add-an-effect)
- [The chip's character](https://dsablic.github.io/sidou/videos.html#chip-character)
- [CHIP SPREAD](https://dsablic.github.io/sidou/videos.html#chip-spread)
- [A beat with the drum kit](https://dsablic.github.io/sidou/videos.html#step-a-beat)
- [A bassline in TRACKER](https://dsablic.github.io/sidou/videos.html#track-bass)
- [A lead in TRACKER](https://dsablic.github.io/sidou/videos.html#track-lead)
- [Generative STEP](https://dsablic.github.io/sidou/videos.html#step-generative)
- [Record over a loop](https://dsablic.github.io/sidou/videos.html#rec-over-loop)
- [Mute and solo](https://dsablic.github.io/sidou/videos.html#mute-and-solo)
- [Play over a song](https://dsablic.github.io/sidou/videos.html#play-over-a-song)
- [Remix a song](https://dsablic.github.io/sidou/videos.html#remix-a-song)
- [Play a .sid tune](https://dsablic.github.io/sidou/videos.html#play-a-sid)
- [Lift a sound from a .sid](https://dsablic.github.io/sidou/videos.html#lift-a-sound)
- [Save and load a song](https://dsablic.github.io/sidou/videos.html#save-and-load)
- [MIDI learn](https://dsablic.github.io/sidou/videos.html#midi-learn)

## The videos

Durations are of the wide cut; each comes as `ID.mp4` (1920 x 1080), `ID-square.mp4`
(1080 x 1080) and `ID-vertical.mp4` (1080 x 1920), with `ID.srt` (the captions, also as a sidecar) and chapter
marks.

| Video | Preview | What it teaches | Length (wide, MB) |
|---|---|---|---|
| [sidou-intro](recipes/sidou-intro.json) | ![sidou-intro](media/videos/sidou-intro.webp) | SIDOU in a minute: GoatTracker 2 songs written on the FM-1, STEP with locks, a song on one SID while you play the other, SPREAD putting the two chips left and right, the chip's character, chord arpeggios, RED MOON RITE, and a closing card for .sid files and LAB | 80.3 s, 8.6 MB |
| [whats-new](recipes/whats-new.json) | ![whats-new](media/videos/whats-new.webp) | The 2.1 highlights on SIDOU LOOP playing: STEP's page copied with ENV, pasted with LFO and undone with EDIT + LFO; GLO latched on TRACKER showing the M1 to S3 boxes and a mute; PLAY on ORDER queuing an entry (NEXT, then it lands on the bar); SCL's large slot popup; FX opening PUNCH on LIVE while the song plays (STUTTER on key 4, ECHO THROW on key 5); and a card for a USB keyboard on the FM-1's own port (experimental) | 65.0 s, 5.3 MB |
| [first-sound](recipes/first-sound.json) | ![first-sound](media/videos/first-sound.webp) | Switch on and play: a key sounds at once, LIVE, three voices, OCT+ | 30.9 s, 2.6 MB |
| [shape-a-sound](recipes/shape-a-sound.json) | ![shape-a-sound](media/videos/shape-a-sound.webp) | K1 closes and opens the filter, K2 adds resonance, PRESETS picks another sound | 32.7 s, 2.4 MB |
| [shape-in-lab](recipes/shape-in-lab.json) | ![shape-in-lab](media/videos/shape-in-lab.webp) | ENV opens LAB from LIVE, K1-K4 cards, SELECT through OSC, FILTER, MOD and FX with the drawings moving, EDIT A/B, EDIT + ARP vary, SAVE keeps as KEPT AS U01 LAB 01, PRESETS finds it on LIVE | 66.4 s, 4.9 MB |
| [send-to-song](recipes/send-to-song.json) | ![send-to-song](media/videos/send-to-song.webp) | LAB while SIDOU LOOP plays: shape SAW LEAD, REC sends it as SENT AS I06, the hint line's APPROX, INSTR shows it, ENV pulls it back exactly (PULLED I06), EDIT + REC replaces it after REPLACE I06? | 48.9 s, 4.6 MB |
| [mute-and-solo](recipes/mute-and-solo.json) | ![mute-and-solo](media/videos/mute-and-solo.webp) | PLAY the built-in loop, GLO + a key mutes or solos a voice | 33.4 s, 2.8 MB |
| [step-a-beat](recipes/step-a-beat.json) | ![step-a-beat](media/videos/step-a-beat.webp) | A new song, a lane on STEP, KICK, SNARE and the hats picked by name, four pages with a tom fill, PLAY, a digi clap on every page | 56.0 s, 4.6 MB |
| [rec-over-loop](recipes/rec-over-loop.json) | ![rec-over-loop](media/videos/rec-over-loop.webp) | TRACKER, PLAY, REC and play a melody over SIDOU LOOP in time | 34.4 s, 3.3 MB |
| [save-and-load](recipes/save-and-load.json) | ![save-and-load](media/videos/save-and-load.webp) | SAVE AS with a name (BEAT 1), NEW, then LOAD it back | 41.5 s, 2.9 MB |
| [chord-arpeggio](recipes/chord-arpeggio.json) | ![chord-arpeggio](media/videos/chord-arpeggio.webp) | ARP on LIVE: a held chord as one voice stepping through its notes, ARP + K1, K2 and K3 for rate, order and span | 33.7 s, 2.7 MB |
| [chip-spread](recipes/chip-spread.json) | ![chip-spread](media/videos/chip-spread.webp) | A song on chip A, the keys on chip B, SETTINGS, SPREAD to 100% and 50%: the two SIDs left and right | 32.8 s, 2.8 MB |
| [chip-character](recipes/chip-character.json) | ![chip-character](media/videos/chip-character.webp) | CHIP: AGE, DAC, THUMP and BLEED, each heard on a riff | 35.7 s, 2.8 MB |
| [add-an-effect](recipes/add-an-effect.json) | ![add-an-effect](media/videos/add-an-effect.webp) | SELECT pages to FX, ALGORITHM its algorithm (DELAY, REVERB), EDIT + K1/K4 its amount and mix | 24.7 s, 2.5 MB |
| [midi-learn](recipes/midi-learn.json) | ![midi-learn](media/videos/midi-learn.webp) | SAVE + K1 opens MIDI LEARN; a controller's CC 21 then turns the cutoff | 26.8 s, 2.0 MB |
| [track-bass](recipes/track-bass.json) | ![track-bass](media/videos/track-bass.webp) | After the beat: TRACKER, REC with the song stopped, a bassline note by note (Am F C G) | 34.9 s, 3.1 MB |
| [track-lead](recipes/track-lead.json) | ![track-lead](media/videos/track-lead.webp) | After the bassline: REC while it plays, a four-bar lead recorded in time | 39.1 s, 3.8 MB |
| [step-generative](recipes/step-generative.json) | ![step-generative](media/videos/step-generative.webp) | After the lead: GLO mutes the bass and drums, a held step's chance (50%), DICE a new lead, MUTATE it, everyone back | 45.5 s, 4.3 MB |
| [play-over-a-song](recipes/play-over-a-song.json) | ![play-over-a-song](media/videos/play-over-a-song.webp) | Load NEON HIGHWAY, play it on chip A, jam on chip B, K1, DELAY (SELECT, ALGORITHM), a mute, REC the jam | 51.0 s, 5.3 MB |
| [remix-a-song](recipes/remix-a-song.json) | ![remix-a-song](media/videos/remix-a-song.webp) | Load PAPER LANTERNS, change it in STEP, a new instrument, a mute, SAVE AS PAPER LANTERNS 2 | 45.1 s, 3.5 MB |
| [play-a-sid](recipes/play-a-sid.json) | ![play-a-sid](media/videos/play-a-sid.webp) | Menu, SIDS, a tune from the store, NOW PLAYING, ALGORITHM changes song, GLO mutes and solos a voice, EDIT + PLAY pauses, PLAY stops | 41.3 s, 2.5 MB |
| [lift-a-sound](recipes/lift-a-sound.json) | ![lift-a-sound](media/videos/lift-a-sound.webp) | THE CONSULTANT in NOW PLAYING: REC asks LIFT WHICH VOICE?, key 2 opens voice 2's last note in LAB as LIFTED V2, the keys play it, K4 shapes it, SAVE keeps it as a USER sound, HOME back to the tune still playing | 35.4 s, 2.8 MB |

## What a video is

- **A payoff first**: the last seconds of the result, then a typed `LOAD"…",8,1` title card
  with the loading stripes, under CHROME COMET played by SIDOU (a capture of the
  `soundtrack` journey in `tools/videos/soundtrack.txt`).
- **Each step**: its number, its headline with one word in an accent colour, its caption in a
  fixed lower third (fading 200 ms out, then the next in), the FM-1's panel with the control in
  use lit (the rest dimmed, a thick ring and a glow, a press that sinks, a turn's arrow and the
  knob's pointer turning, a hold's ring filling like a timer), a C64 sprite pointer that glides
  to it, and a label in plain words beside it (`HOLD GLO + KEY 2`) that glides with it. The
  screen, three times its size and pixel-exact, outlines the region where the result shows,
  moving only when the region changes; its frame glows softly on the song's beat. Each step shows
  its caption before its action and holds long enough to read it and to see the result.
- **The end**: the result held, the screen easing back out.
- **60 fps**: the camera and the overlays move at 60 fps; the screen is the firmware's, fully
  drawn frames only, at its own 25.
- **The sound**: the capture's own audio, the parts crossfaded, brought to -16 LUFS by a peak
  limiter, a straight gain and a second limiter (FFmpeg's loudnorm missed the target on punchy
  takes), the second limiter at 192 kHz where the AAC encode would take a true peak over -1 dBTP,
  and turned down where it would still take a sample peak over -1.5 dB or a true peak over
  -1 dBTP; a render off -16 LUFS by over 1 LU or over -1 dBTP fails.

The look lives in `tools/videos/template.py` (layouts, colours, fonts, wipes, cards), the
panel's geometry in `tools/videos/panel.py` (after fm1-emu's panel drawing, MIT), what happens
when in `tools/videos/make.py`, and per-video settings (no teaser, the soundtrack under some
steps, the tempo for the beat glow, where the preview is taken, `"video": false` for a recipe that
is a check rather than a video, as `first-run` and `arp-visible`) in `tools/videos/videos.json`.
A recipe step's optional `focus` (the control, a screen region, the callout) and `chapter`
steer it ([recipe-schema.md](reference/recipe-schema.md)); without them the step's first input
gives the control and the label.

## Regenerating

```
tools/make-videos                       # every video's recipe, all three cuts, into build/videos
tools/make-videos --recipe step-a-beat  # one (repeatable)
tools/make-videos --fast                # half resolution, fast x264: a quick look
tools/make-videos --formats wide        # only some cuts
SIDOU_VIDEOS_VERSION=1.5.0 tools/make-videos   # the corner's version, before CMakeLists.txt has it
```

It needs the fm1 build (`build/fm1`, or `SIDOU_FM1_BUILD`), Rust, `uv` (Python with Pillow
13.0.0, fetched by uv) and ffmpeg with libx264. The captures are cached under
`build/videos/cache`, keyed by the firmware image, the recipe (and the recipes it starts
after), its songs and the harness's sources: a change of the look re-renders without the
emulator, a change of the firmware or the recipe captures again. A recipe's `prerequisites.tunes` (starter-pack `.sid` files, as SIDS plays them) go into the
emulated store like its `songs`. The captures run several at
once; each video's frames render on every core and go straight into ffmpeg.
`build/videos/report.json` has each video's length, sizes, render time, loudness and frames'
digest. `tools/videos/measure.py ID --media MP4` prints a video's pacing (each step's time against
its caption's reading time), camera moves, pointer jumps, held-back LCD frames and loudness; the
tooling's tests are `uv run --no-project --with pillow==13.0.0 python -m unittest test_videos`
in `tools/videos`.

A firmware change that alters the screens (help cards, the menu, STEP's numbering) needs only
this one command; a recipe that no longer runs as written stops it with the failing step
named, like `--check-recipes`.

**Deterministic:** the same firmware, recipes and Pillow give the same frames, byte for byte
(`build/videos/ID.frames.sha256`, one SHA-256 a frame). The MP4 and the normalised WAV came out
byte for byte the same too when rendered twice on the same machine (ffmpeg with `-fflags
+bitexact` and one x264 thread), but another ffmpeg or x264 build may encode the same frames to
other bytes: the frames' digests are the check.

The previews here are the one place generated media is committed: `docs/media/videos/*.webp`
(4 s, 480 x 270, under 300 KB each). The MP4s stay in `build/`.

## Credits for the videos

- **Inter Tight**: the Inter Project Authors (OFL-1.1), the videos' headlines.
- **fm1-emu**: Joakim Eriksson (MIT); its panel drawing gives the videos where each control sits.

These are for the videos only, so they are here rather than in CREDITS.md, whose sections are also
the device's ABOUT pages.
