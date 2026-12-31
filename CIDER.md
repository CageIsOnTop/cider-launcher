# Cider

Cider is a performance fork of VODKA: the 0.9.2 snapshot with Cider's own work on top. The upstream README, notices and GPL terms stay in place. These are the working notes behind it, with what was measured and what was not. Commits and branches named here, such as `vanta-0.9.2`, are from development before the project was published and are not in this repository.

## Goal and rules

Steady 30 **rendered** FPS (33.33 ms), about 25 (40 ms) in heavy scenes, on an 8 GB RTX card and a 6-core CPU. Resolution, textures, distance, lighting, effects and ray tracing stay as the player set them. Generated frames are counted separately. A faster run with missing draws or an unexplained visual difference fails. Measurements and player files stay outside Git.

## Name and look

Cider was called VANTA until 2026-12-31. Branch names keep the old name.

- **Names:** the programs are `cider.exe` and `cider-launcher.exe`, the application identifier is `app.cider.launcher`, and the markers are `CIDER-BUILD-ID`, `CIDER-CPU` and `CIDER-SOURCE`.
- **Version:** Cider counts from 0.0.1. Versions from 0.4 to 0.9.2 in the changelog, the code and these notes are the original project's. `CURRENT_VERSION` therefore sorts below every upstream release, so nothing may compare the two while `UPDATES` is off.
- **What keeps the old name:** the text of the files that identify the shader cache (`shader_cache.rs`, `pipeline/host.rs`, `crates/larp-shader`), so existing caches stay valid; credits and links to the original work; the changelog; and the addresses that runtimes and the benchmark tool are downloaded from, because Cider has no server of its own.
- **First start:** `previous.rs` copies settings and benchmark history from the old folder. Saves and caches stay where they are, and the settings keep pointing at them. The old folder is not changed. `vodka-portable.txt` still turns on portable mode.
- **Drivers:** Windows and the NVIDIA driver treat `cider.exe` as a new program, so per-program settings made for the old name do not apply, and the driver may build its own shader cache once more.
- **Links:** the website, chat, donation, release and bug report links are gone.
- **Updates:** off. The updater code still knows only upstream releases, which would replace Cider. `UPDATES` in `launcher/src-tauri/src/platform/mod.rs` holds the switch.
- **Look:** a floating bar along the top holds the pages, the search and the window buttons. One sheet of glass below it holds the sections, the rows and the help for the chosen row. `launcher/src/cider.css` has the layout. Each theme mixes its own colours into the background. The in-game menu follows it, without the see-through gradient.
- **Theme:** `cider`, deep violet with a pale blue accent, is the default. A saved Ember theme without custom colours moves to it once. Every earlier theme is still there.
- **Icon and mark:** drawn by `launcher/brand/make-can.py`, which writes the launcher's icons and the shapes for the page and the in-game menu. It needs Pillow.
- **Experimental tab:** holds what is not proven: `LARP_MISSING_FIRST`, six picture fixes, the INT8 upscaling models, the weather fix, neural rendering and the engine overrides. Their defaults did not change. All are off unless the player turns them on.
- **Picture fixes:** six faults of the title's picture, each with an opt-in switch, ported from Suspect 3.2.2 on 2026-12-31. None has been seen in the running game yet.
  - Four patch the title's code (`apps/larp/src/picture_fixes/`): `LARP_FIRST_SPEED`, `LARP_WATER_ORDER`, `LARP_PHONE_EXPOSURE` and `LARP_WATER_GLASS`. Each checks the build's hash and the bytes around its places, and writes nothing if they differ. All places match build 1.0.2.1. They change no pipeline, so they are on the manifest's list.
  - `LARP_FAR_PLANTS` adds a barrier to six culling programs (`by_hash/far_plants.rs`) on hosts of 32-lane waves. The data and the code that reads it stay out of the translator's digest, like the raw reflections. With it on, those six programs are keyed by the translator's sources, because the shipped table describes the stock ones.
  - `LARP_STEADY_LIGHT` puts `shaders/steady-light/` in place of the folder's file for `34fb51b8a0312e82`. The program is compiled into `cider.exe`, only for the view heap of a million descriptors. Anything unexpected in the translation leaves the folder's file in use, with a line in the log.
  - Both shader switches stay off the manifest's list on purpose: changing them refreshes the startup pipeline list.
- **Mods:** a wall of pictures (`launcher/src/mods.ts`, `mod-art.ts` draws one for each mod from its name). `launcher/src-tauri/src/mods/install.rs` adds files, updates from linked repositories and switches back. It keeps every replaced file, undoes a change that fails part way and records origins in `mod-installs.json`.
- **Mod search:** `mods/catalog.rs` reads three lists (aVIary, PortWatch, GitHub topics) and keeps them in `mod-lists`. `launcher/src/mod-store.ts` draws the shelves, the search and the page of a mod, and `markdown.ts` shows the author's text without links, pictures or HTML.
- **Sources and views:** each listing keeps every site that has it (`Listing::sites`), so choosing one site also finds mods merged with another list. The chosen view is kept in the launcher's web storage (`mods-look`).
- **Mods folder:** `mods::make_folder` creates it beside the core when the launcher starts or reads the mods. Loading in `apps/larp/src/mods.rs` is unchanged from 0.9.2.
- **Whole mods:** `mods/packages.rs` adds, updates, switches and removes a mod with all of its files. `mod-packages.json` lists them. `mod-change.json` exists only while files move, and the next start undoes a change that was cut off. `mods/place.rs` decides where files go, `mods/archive.rs` opens ZIP itself and 7Z and RAR through the `tar.exe` of Windows, and `mods/guard.rs` asks Windows Security.
- **Key check and crash search:** `mods/keys.rs` reads keys from settings files and listings. `mods/hunt.rs` halves the list of suspects and keeps its state in `mod-search.json`. Other changes to mods wait until it ends.
- **VISE packages:** `packages/<id>/` beside `scripts_dir` is switched as a whole folder, by moving it to `packages/.disabled/<id>/`, the form VISE documents. `mods/place.rs::packed` keeps such a folder whole when a download holds one. Covered by unit tests; not yet tried with VISE in the running game.
- **Replaced files:** `Package.replaced` in `mod-packages.json` remembers which files of the player a mod took the place of. Removing the mod puts them back.
- **aVIary signature:** `catalog.rs::genuine` checks the Ed25519 signature over the raw list with `AVIARY_KEY`. A list saved before this check is fetched once more.
- **Credit:** these parts are based on Palm (MIT, `third-party/palm`).
- **Not tested yet:** a mod from the lists in the running game.
- **Switching windows:** `crates/larp-hle/src/background.rs` has one thread that asks Windows whose window is in front, at once on a change and otherwise every 2 s (0.5 s while away). Nothing counts as away until the game was in front once. In front, a frame pays one relaxed load for it.
  - `background_fps` holds the title's blocking flip before the clock plans it (`frame/background.rs`), so to the pacer it is one more slow frame. A benchmark turns it off through `LARP_BACKGROUND_FPS`, which is on the manifest's list of variables that do not change a pipeline.
  - `background_mute` mutes the game's own entry in the volume mixer. Windows keeps that mute after a crash, so `background-mute.txt` beside `settings.ini` names what was muted, and the next run gives it back.
  - `sticky_keys_guard` (`crates/larp-core/src/shortcuts.rs`) sets the three shortcuts aside for the session only and never writes the registry. Every way the process ends puts them back, and a run that was killed is repaired by the next.
  - The three are this PC's own, so no profile carries them.
- **Settings codes:** `launcher/src-tauri/src/settings_code.rs`. The numbers in `settings_code_table.rs` are the format: only add at the end. A test fails when a new setting is in neither list there.
- **Not tested yet:** the cap, the mute and the shortcut guard in the running game. The mute was tested on a silent stream of a test program, and the title's spatial sound may be another matter.
- **Cache impact:** none. No file in the shader cache's identity changed.

Checked by unit tests and by pictures of the launcher page and the menus. Not yet looked at in the game.

### Words

- The English sentence is the key of each translation in `launcher/src/locales/`. Rewording one means renaming the key in all 14 files.
- Messages from the launcher core reach the page as English text. `launcher/src/backend-text.ts` recognizes them by pattern, so a change in Rust needs the same change there, and in the prefixes `logs.ts` looks for.
- `launcher/src/pages/settings/engine-copy.ts` holds the engine overrides in the words of F10. Tests keep both equal and every language complete. The translations have not been read by native speakers.

## State of the 0.9.2 line

| Change | What it does | Checked so far |
| --- | --- | --- |
| Upload heap counters, shared archive paths | Merged from 0.8.1 | Unit tests |
| Exact render losses (`host/losses.rs`) | Whole-number totals for every frame. The old line rounded to whole draws a frame and showed one interval in five. Three kinds of loss that were never counted now are | Unit tests |
| Independent memory readings (`host.rs`, `heaps.rs`) | A failed reading of shared memory no longer discards the card's own figures or lifts the upload guard | Unit tests |
| GPU time by class, `LARP_CARD_TIMES=all` (`cardzones.rs`) | Totals for draws, dispatches and the layer's own work, and every kind instead of forty | Unit tests |
| `LARP_PRESSURE_THINNING=0` (`cardmem.rs`) | Keeps requested texture detail when memory is short. Default unchanged | Unit tests |
| Storage cache header (`store.rs`) | A passing disk error no longer erases the cache | Unit tests |
| Settings output (`settings.rs`) | A closed launcher pipe can no longer panic the input thread | Unit tests |
| Agility SDK message, background mode warning (`host.rs`) | Name the missing file and make a refused mode visible | Unit tests |
| Late pipelines (`pipeline/make/late.rs`) | Logs how long a skipped pipeline was queued and compiled, and whether its blob was used. At most 16 lines in five seconds | Unit tests |
| Refused threads (`xasync.rs`, `lifecycle.rs`, `apu/workers.rs`, `gameinput*`, `created.rs`, `texture.rs`, loader `threads.rs`) | When Windows refuses a thread, the work runs on the calling thread, or the title or log is told. It was a crash. Large texture copies are as fast as before (1.7 to 2.2 ms each, old and new) | Unit tests, most of them with every thread refused. The input and process exit paths have none |
| Raw reflection stub test (`beer.rs`) | The upstream test let the compiler put an operand in `rbp`, which the test overwrites. Its registers are now fixed. The stubs themselves are unchanged | Unit tests |

The `larp-gpu`, `larp-hle`, `larp-formats` and `larp-loader` unit tests pass. "Unit tests" means those suites pass with the change in. It does not mean every line has a test of its own: the output pipe and startup message changes have none.

Twelve of thirteen selected hardware tests passed on an RTX 3050. The GPU detiling comparison did not run, because it needs the optional D3D12 debug layer (Windows Graphics Tools).

The build at `0c4d2dd` has run in the game, five warm sessions on an RTX 3050 with no crash. The refused thread changes came later and have not. None is claimed to raise the frame rate.

### Fixed: entity boxes near the start of a buffer read as zero

The title puts the entity boxes that `CS_ShadowTileClassify` reads (12-byte elements) on any 16 bytes. Where they miss the 12-byte grid, the layer reads them through a second buffer placed 64 or 128 KiB further into the same heap. A view in the first 64 KiB, or the first 128 KiB for some positions, had nothing to start from, so it was left null and read zeros. Every logged session had at least one, on 0.8.1 and 0.9.2, all at such a position.

The spare 128 KiB a loose window's heap kept behind the copy now lies in front of it, and the fed graphics heap gets the same. Cost: 128 KiB of card memory. Views that worked before use the same buffers as before. Two tests read the bytes back on an RTX 3050 (`a_window_view_near_the_start...`, `a_fed_heap_view_near_the_start...`, ignored by default). No cache impact beyond a new build's. The refusals are gone in the game and the player saw no fault; no before and after pictures were compared.

### First 0.9.2 measurements

29 December 2026, RTX 3050 8 GB, Ryzen 5 5600GT, 1920x1080, DLSS Quality, 90 seconds a scene. Means in ms a frame:

| Run | Still | Driving |
| --- | --- | --- |
| Baseline 1 | 52.6 | 53.1 |
| Baseline 2 | 53.4 | 53.5 |
| DLSS INT8 (`m-int8`) | 52.0 | 51.4 |

INT8 has one run, taken last, and its picture has not been compared: a hint, not a result. Driving is level with 0.8.1 (18.7 to 18.8 FPS against 18.9 to 19.4 warm). The still scenes cannot be compared: these drew about 7,400 objects a frame, those about 6,000.

DLSS alone on the same card, blank pictures, median ms for one upscale to 1920x1080 (`ngx_times_super_resolution`, desktop in use):

| Render size | K (default), five runs | INT8 (`m-int8`), three runs |
| --- | --- | --- |
| 1280x720 | 7.1 to 8.6 | 5.0 to 6.0 |
| 1120x624 | 5.7 to 7.4 | 4.1 to 5.0 |
| 960x544 | 4.6 to 6.0 | 3.3 to 4.1 |

INT8 saves about 2 to 3 ms at Quality. The older presets E and F took 7.1 to 8.4 ms, no less than K, so they stay refused. The game's own report shows 5.8 ms for K, so use these to compare models, not to predict a frame.

GPU time report (one run, still / driving, ms a frame): DLSS 5.8 / 5.7, idle between lists 6.8 / 6.5. Of the idle time 3.7 / 3.1 is a submission not yet sent and 1.8 / 1.9 a wait for the copy queue.

The unsent time is one stretch a frame, up to 12 ms: a submission reaches the card after the one before it has ended. Most others wait 11 to 27 ms in the queue. Reflex holds each game tick 30 to 35 ms so that work arrives just in time, and any variation then leaves the card idle.

A second GPU time report with Reflex off supports this. One run each, same scenes (about 7,400 draws a frame), ms a frame:

| Still / driving | Reflex on | Reflex off |
| --- | --- | --- |
| Submission not yet sent | 3.8 / 3.0 | 0.0 / 0.1 |
| All idle time between lists | 7.0 / 6.5 | 1.8 / 2.5 |
| GPU work | 47.6 / 48.2 | 49.4 / 48.9 |
| Frame | 54.7 / 54.8 | 51.4 / 51.5 |

The runs carry the timing marks, so the frame times are not a score. The price is input delay: submissions then queue 41 / 35 ms ahead of the card instead of 26 / 24, and the tick no longer waits. The delay itself was not measured. The default stays on.

The adaptive pacer is not the main cause. It added 0.1 to 0.5 ms a frame in the still runs after the warm-up, where the gap was 3.7 ms. In the warm-up it held 5 ms a frame at the usual frame rate, with half the variation of 0.8.1.

Late pipelines while driving fell from 98 in the warm-up to 87, 21 and 10. Without a blob the driver took up to 3.3 seconds for one. With a blob the longest waits were in our own queue, up to 0.46 seconds.

### A faster setup for 8 GB cards

29 December 2026, same card and scenes, one run each, frame generation off. The fast setup is INT8, Reflex off, DLSS Performance (960x544) and draw distance 70% together:

| | Normal | Fast |
| --- | --- | --- |
| Still, FPS (mean ms) | 18.6 (53.7) | 26.7 (37.5) |
| Driving, FPS (mean ms) | 19.0 (52.8) | 23.4 (42.7) |
| Still, 1% low | 16.1 | 20.7 |
| Driving, 1% low | 13.9 | 14.9 |
| Draws a frame, still / driving | 7,617 / 7,564 | 6,366 / 7,111 |

A single pair, and the harness marks neither run as fully warm: a strong hint, not a release result. Which change gave how much is not known.

The player saw soft plants and trees until close, and soft textures on characters. Input felt the same. The texture bias followed the render size as it should (-1.58, then -2.0). Draw distance 70% also brings the world's detail switch nearer (`world_lod` 0.7), which fits the trees; the render size fits the characters. So this is not a default.

Two setups with full draw distance, both INT8 and Reflex off, one run each:

| | Normal | Sharp (1280x720) | Middle (1120x624) | Fast |
| --- | --- | --- | --- | --- |
| Still, FPS | 18.6 | 20.2 | 21.6 | 26.7 |
| Driving, FPS | 19.0 | 20.9 | 20.9 | 23.4 |
| Driving, 1% low | 13.9 | 12.6 | 12.3 | 14.9 |
| Draws a frame, still / driving | 7,617 / 7,564 | 7,954 / 6,901 | 7,862 / 8,137 | 6,366 / 7,111 |

The routes differ in load, so driving does not separate Sharp from Middle. Sharp's still part also had a short loss of focus.

The driving dips follow the number of objects. The slowest 3% of frames had 8,700 to 10,200 draws against 6,000 to 7,400 usually, and a frame grew by 2 to 3 ms for each 1,000 draws. Preparing the submission took 5 to 12 ms more in them. Next: raise only the small-object cutoff (`small_cull_threshold` 2, the title's own is 1), which leaves tree and grass distances alone.

The fix for entity boxes held in the game: no 12-byte view was refused in three sessions, and every earlier session with the fault logged it.

The player chose Sharp: 1280x720 and full draw distance stay.

In the GPU time report from the earlier build, no single shadow, fog or lighting pass took more than about 1.2 ms; that work is spread over hundreds of passes, most without a known name. The dearest named work standing still was foliage: 4.9 ms for two passes, and 0.75 ms for ground cover.

`LARP_SETTINGS_FOLLOW=<file>` lets a file change settings during play, so one session can measure many of them in the same scene, each between two stretches of the unchanged setup. It is off unless set, writes nothing to settings.ini and has no cache impact. Of the layer's own options it takes frame pacing and Reflex.

The first sweep (Sharp setup, about 7,900 draws a frame, 46.4 to 47.8 ms in the undisturbed stretches) found no saving above noise, about 0.3 ms:

- Already at the lowest on the Series S profile: local, grass, see-through and long shadows, traced sun shadows and distant lights, height-map and screen-space sun shadows, the lighting of volumetrics, the ray-tracing structures, trees.
- Changed without a saving: fog, lighting, light through thin surfaces, screen-space samples, traced moving shadows, particle shadows, grass distance (0.5) and the small-object cutoff (2). The last two did not lower the draws either, so draw distance 70% gains by `lod_scale`. The title took each value; its effect on the picture was not checked.
- Global illumination and subsurface scattering show none either, but rebuild the targets and have few clean frames.
- Not measured: the quality of sun shadows and soft shadows. The rebuild took longer than the stretch.

The second sweep (same setup and kind of scene, one session, about 47 ms a frame):

| Setting | Saved, each pass | Fewer draws |
| --- | --- | --- |
| Draw distance 90% | 2.2 ms (the first pass is spoiled by a scene change) | about 60 |
| Draw distance 80% | 3.6 and 2.7 ms | about 500 |
| Draw distance 70% | 5.8 and 5.1 ms | about 900 |
| `lod_scale` 0.75 alone | 3.9 and 3.5 ms | about 800 |
| Sun shadows low, soft shadows low, decals low, parallax low, water reflections off | none above noise | none |

Frame pacing costs no measurable frame rate. With Reflex off the pacer holds about three frames in four, but without it the frames took as long (0.2 ms apart) and came less evenly (deviation 5.5 ms against 1.3 to 3.3). It stays on. The wait overlaps the card's own.

### Foliage, offline

The two foliage mesh shaders were compared with their retired hand-written versions in a private D3D12 rig (made-up plants, RTX 3050, medians of 31 alternating runs, a shader against itself 1.00x). The game was not run.

- The retired rigid shader drew garbage in plain direct draws because of a division inside a branch. Moved out, it covers the same pixels as the translation (at most 1 of about 4,100 differs) and its world positions differ by 0.7 mm or less in 99.9% of pixels (5 mm in the packed list case). The skinned one differs at 0 to 11 pixels of about 5,200, and 1% of its pixels by more than about 1 mm (2 mm in packed groups). Neither is equal bit for bit.
- Vertex work, translation over replacement: rigid 1.09x to 1.36x, skinned 1.00x to 1.35x; packed groups 0.98x to 1.18x.
- Computing the wind once per plant behind a group barrier was slower in most cases (0.58x to 1.29x of the retired version). Doing it once per wave, without a barrier, is what was kept.
- Limit of the gain: the two passes take about 4.9 ms standing still and 1 ms driving, pixels included. At 1.2x, all of it vertex work, that is 0.8 ms of a 47 ms frame. How much is vertex work is not known.

The fixed files stay in `shaders/disabled`: not built, not shipped, no cache impact. What they still need is in the README there.

#### In the game

One pair of runs, the same build with and without `LARP_PLANT_TRIAL=1`, SHARP settings, one still view full of plants, GPU time by pass. The first 20 s of the control showed a lighter view (4,800 to 5,300 draws against 6,400 to 6,500 later), so the last 40 s of each are compared:

| Mesh work, ms a frame | Now | Fixed shaders |
| --- | --- | --- |
| Rigid foliage | 2.92 | 2.47 |
| Skinned foliage | 3.97 | 3.85 |
| All other mesh draws, which did not change | 14.04 | 13.40 |

The unchanged work also fell by 4.5%, so the views were not quite alike. That leaves roughly 0.3 to 0.6 ms of about 51 ms, nearly all from the rigid shader; the skinned one shows nothing beyond the difference in view. The player walked through plants with the fixed shaders and saw nothing wrong. Clocks were alike (2.04 GHz) and no error or refusal was logged.

One pair on one card is not enough to change the default, and the gain is about 1%. The switch stays off.

Open: 40 seconds before the end, Reflex went on for 12 seconds and off again. Frames then rose from 47 to 62 ms within 12 seconds at the same draws, 50 ms of it inside the present, and stayed there to the end of the session. The first such switch in the session did not do that, but the scene changed after it. The cause is not known: the driver's state or the card's clock would both look like this, and the clock was not recorded. A short check that records it is ready. A session that starts with Reflex off has not shown it.

### Same picture, less work

29 December 2026. The rule: the title's default settings are the reference. Nothing that lowers resolution, detail, distance, density, effects, sound or behaviour counts as a speedup, whatever it saves.

What the defaults change against the title's own behaviour (read from the code and one default run on the 8 GB card):

| Default | Effect on the picture |
| --- | --- |
| Launcher profile is Series S; the bare runtime's is Series X | A different set of title settings |
| DLSS Quality replaces the title's upscaler at the same render size, with light sharpening after it | Different image, no fewer pixels |
| Title anisotropic samplers use 16x | Raised, at some cost |
| **Streaming category budgets are about 10% lower on cards under 10 GB** (`pager.rs`, `auto_category_target`) | Can lower texture detail when a category is full. Whether one was is not logged |
| **Pressure thinning drops mips when card memory runs out** (`cardmem.rs`) | Lowers detail when it triggers. It never did in our logs |
| Draws whose pipeline is late are skipped until it is ready | Brief. 72 draws and indirect calls in 16,236 frames |
| Six recording threads on a 6-core CPU turn the title's async compute off (`subrender.rs`) | None |
| Reflex and the frame pacer | Timing only |

Our own benchmark was not quite the default either: it loaded an INT8 mode and the weather fix, which the launcher leaves off. The speed test below does not.

Ranked candidates. None is proven in the game yet, and all are off:

| | Change | Most it could save | Main risk |
| --- | --- | --- | --- |
| 1 | `LARP_SUBRENDER_WORKERS=5`: async compute back on | A part of 16.9 ms of compute a frame. How much the title moves is unknown | One recording thread fewer on a CPU that is 92 to 96% busy. A skipped depth plane pass on compute lists would be a wrong picture |
| 2 | `LARP_CARRIERS=1`: about 146 title recordings in fewer lists | A guess of 0.1 to 0.4 ms on the card, and CPU work | A missing title barrier that list ends hid |
| 3 | `LARP_PRELUDE_UPLOADS=all`: uploads in the submission's own call | 0.5 ms, the wait for the copy queue | Copies take graphics queue time; wrong geometry |
| 4 | `LARP_UNLOCK_SKIP_UNCHANGED=1`: unchanged buffer objects are not sent again | A part of 16 MB a frame | Hashing costs CPU |
| 5 | Wider struct loads in translated shaders (`opt.rs`, `unsigned_max` for counted loops) | Likely well under 1 ms | Every program is translated again once |

Of the time between lists reported earlier, about 1.05 ms is the report's own timestamp read-back, so fewer lists save less than it seemed.

Looked at and left alone:

- The frame pacer aims at 50.0 ms in heavy scenes, but its target follows the load and an earlier sweep found no gain without it.
- Reusable textures dropped while the card has room: small ones, and keeping them would block compaction.
- `LARP_CBV_SCRATCH_REUSE`, `LARP_ASYNC_CLOSE` and `LARP_COPY_SLAB_BINS` have recorded losses.
- Writes straight into card memory need Resizable BAR, which is off on the test PC.
- Long driving frames follow object count and submission preparation, not streaming, as far as the logs can tell.

Restoring the full streaming budgets is a quality fix, not a speedup: at most about 135 MB more, with about 1 GB spare in ordinary play but 80 to 90 MB at two moments of a settings sweep. It stays a candidate until a run logs the headroom (`--stream-budget 4000` gives it without a code change).

The log now says how many submissions a frame the title makes to its compute queues (`title compute submissions a frame`), and nothing when it makes none. Windows' engine counters cannot tell: this driver shows a compute queue's work as 3D. No cache impact.

#### First in-game test of async compute

30 December 2026, RTX 3050 8 GB, title defaults, one minute standing still, one run each in this order:

| Run | FPS | Frame | Slowest 1% | Draws |
| --- | --- | --- | --- | --- |
| As it is | 19.58 | 51.1 ms | 17.5 FPS | 6,658 |
| Five recording threads, async compute on | 19.91 | 50.2 ms | 14.0 FPS | 6,054 |
| As it is, again | 21.48 | 46.6 ms | 19.2 FPS | 5,990 |

**No gain shown, and it stays off.** The two unchanged runs differ by 4.5 ms with 10% fewer draws in the second, so the scene was not the same and one run each cannot settle a small difference. Against the unchanged run with a like number of draws, async is 3.7 ms slower and its slowest frames are worse. The switch did work: the title made 12 compute submissions a frame. No fault was logged beyond one buffer view left null, seen once and only in this run.

One open question: with async on the frame pacer held frames for 10.5 ms on average, against 2.0 and 4.4 ms, with most frames at its 50 ms ceiling. A test that turns pacing off and on inside one session will say whether that hides a gain.

**Open: shadows on plants flicker slightly or look odd.** Reported in the runs with and without async, so async is not the cause. Cause unknown. These were the first runs without the INT8 upscaling model and the weather fix, and nobody reported it before, which makes both suspects and proves neither. Next is a run that saves bursts of consecutive frames while one shadow setting changes at a time. Capturing also turns off some barrier folding, so a flicker that vanishes in the pictures points there.

#### What the plant shadow pictures show

30 December 2026. Ten bursts of 16 consecutive full-size pictures, one shadow setting changed at a time, the unchanged settings first and last. The character and the HUD are left out of the numbers.

- The fault is in the default picture. Leaves move smoothly, but the sun and shade on them move in steps: a patch of light stays put for some frames, then changes in one. The steps come two to four frames apart without a fixed rhythm, mostly on the large palm leaves in broken sunlight.
- No setting tried removes it. Higher sun shadow, see-through, grass, screen-space and ray-traced sun shadow settings, and moving-object ray-traced shadows off, all stay within what the two unchanged bursts differ by.
- Soft shadows at low make it far worse: patches of the grass change about ten times as much from frame to frame. The default is high, so leave it there.
- No fixed dot pattern from the upscaler was found.

Pipelines for depth-only shadow draws are made at once, so late pipelines do not drop them. Working theory, unproven: the title redraws its sun shadow maps in turns, which shows more at 20 FPS than at 30. `LARP_SHADOW_TRACE=1` logs each shadow pass the title records (`shadow trace:` lines). It is off by default, for diagnosis only, and has no cache impact. A second set of pictures with it on should tell whether the steps match the frames in which a map is redrawn.

If they match, this is how the title draws and not a Cider fault. Redrawing the maps more often would then cost time.

#### Correction: the sun shadow maps do not take turns

30 December 2026. Three bursts of 32 pictures on the default settings, with `LARP_SHADOW_TRACE=1`. **The working theory above is wrong.**

- The title records all four sun shadow passes (23 to 26) every frame. None of them follows the jumps on the leaves: the best correlation is 0.37 for pass 23, and the others are 0.11 or less. The log shows that a pass ran, not that it drew every caster again.
- The jumps have no reliable rhythm. Periods of two to six frames were tried on ten bursts, and what stood out in single bursts did not repeat in the others.
- They are also rarer than the text above suggests. At most 53 of about 9,000 patches of 12 by 12 pixels jump in one frame. Many other changes on the leaves are gradual.
- The largest event was a shadow crossing the leaves from left to right in about half a second, after which the light came back as it was. Something passed in front of the sun. That is not a fault.
- The pictures were about 72 ms apart, against about 56 ms in play at that spot, so movement looks coarser in them than on screen.

What is left is small, irregular changes of light on leaves that move in broken sunlight. That can be the title's own look at a low frame rate. There is no console picture to compare with, so a Cider fault is neither shown nor ruled out. Not yet compared: the INT8 upscaling model and the weather fix, both on in the runs where no flicker was reported.

#### Plant shadows: four causes tested without the game, none holds

30 December 2026, from the pictures already taken and a test that runs the real upscaler on the RTX 3050. **No fault found, so nothing was changed.**

- **Wrong shadow tiles: no.** The sun shadow programs seen in the timed runs (`922e1d0e`, `be6ce5d8`, `ab5455fc`) use paired lanes, a form an older note blames for dark tiles on foliage. A search for whole tiles of 16 and 8 drawn pixels that change together found no more on the tile grid than off it, in 13 bursts. It found every tile planted as a check.
- **The mask the upscaler does not get: no.** The log says the title's reactive mask does not reach DLSS (`source=None`). In the test a mask over the moving shade changed no pixel at all, so passing one on would not help here. Preset M also came out the same as K, bit for bit, on this card.
- **The upscaler holding old light: hardly.** `LARP_TEST_SR_SWAY` moves smooth patches of shade over a still picture and compares what goes in with what comes out. In slow shade 7.5% of the changing patches jump going in and 11.7% coming out; in fast shade 72% and 69%. INT8 gives the same as the normal model.
- **The weather fix: not a drawing change.** It changes which weather comes when. It can bring a sunnier or cloudier scene, no more.

**What the jumps are worth.** By the same count 15 to 25% of the changing patches jump in the game's pictures. Smooth, faultless shade gives 7 to 72% at the same frame rate, depending on how fast it moves. So the jumps are no evidence of a fault: soft shadow edges that move about 19 times a second look like that. This does not prove there is no fault. The test shade is made up, there is no console picture, and a flicker that shows on the screen but not in saved pictures would be missed.

To go on, it needs a place where it is plain to see: a clip or picture with the spot marked.

## Comparing three speedups inside one session

**A stray program ran beside these tests.** A file search left over from development used about one processor core from 23:19 on 29 December until it was stopped at about 03:33 on 30 December. Every run between those times had it: the single speed runs, pacing, the three speedups together and alone, Reflex, and both card timings. It ran the whole time, so on/off comparisons inside one session had it on both sides. Absolute frame times may be a little too slow, by an amount not measured. The small results on processor-side speedups (carriers, skip unchanged) are the least certain and should be repeated before they are relied on.

Identical separate runs differed by about 2 FPS, more than carriers, prelude uploads or skipped unchanged data could each save. `LARP_TRIAL_FOLLOW=<file>` (`crates/larp-gpu/src/trial.rs`, diagnosis only, no cache impact) lets a test turn those three off and on in one scene. The file names the ones that are off: `carriers`, `uploads`, `unchanged`. It only works on a speedup that its own switch turned on at start, and does nothing when unset.

- Uploads change route only as a submission begins, under its lock, so one submission's uploads all go one way. After the change the copy queue still waits for what an earlier prelude wrote.
- Carriers off means limits of one recording a list, nothing held and no list left open. The placing step itself still runs, so the "off" stretches carry a little of its cost and may slightly understate the gain.
- Unchanged-data checks simply stop. Every upload is still numbered, so a hash taken before cannot match a later one.

The larp-gpu library tests pass with all three switches off and with all three on (2,816 each, 88 ignored). That shows no gain and says nothing about the picture. All three stay off by default until an in-game run shows a gain larger than its error and the picture has been checked.

### Result: together they are slower

One session on an RTX 3050 8 GB, default settings, camera still (7,360 to 7,470 draws a frame in every stretch), no fault in the log. The three together cost 5.78 ms a frame, give or take 0.24 (two standard errors, 8 passes, each between 5.2 and 6.4 ms worse). Frames took 62.3 ms with them and 56.6 ms without.

Preparing on the CPU fell by 1.1 ms, but Reflex's sleep, which here follows how long the card is busy, rose by 5.7 ms. The driver put the card at about 90% busy both ways. So the card's work grew, and CPU savings do not shorten these frames. The log does not say which of the three did it. The next test turns each on alone. All three stay off by default.

### Each alone: prelude uploads is the slow one

One session, same card and settings, camera still, four passes each, no fault in the log. Errors are two standard errors.

| Alone | Saved a frame | Verdict |
|---|---|---|
| Carriers | +0.02 ms, give or take 0.25 | No gain here |
| Prelude uploads (`all`) | -6.67 ms, give or take 0.09 | Slower in every pass. Do not enable on this card |
| Skip unchanged | +0.35 ms, give or take 0.23 | All four passes better (0.14 to 0.68), but with four passes this is borderline |

Prelude uploads saved 0.5 ms of CPU preparation while Reflex's sleep grew by 6.9 ms, so the card's work got longer. Why is not known. All three stay off by default. Skipping unchanged data could be worth about 0.35 ms of 56, under 1%, and still needs more passes and a picture check. These frames are limited by the card, so the next work belongs there.

### Where the card's time goes

From an earlier timed run (SHARP settings, INT8 upscaling, Reflex off, a view full of plants, one minute, 50.2 ms a frame), so it is not the default setup. Averages a frame:

| | ms |
|---|---|
| Draws, 257 kinds named, the heaviest three 8.1 ms (two of them foliage) | 24.0 |
| Compute, 432 programs named, none above 0.8 ms | 15.7 |
| DLSS | 4.0 |
| The layer's own work besides DLSS (uploads, ray-tracing builds, copies back, depth twins) | 2.6 |

The rest, about 4 ms, lies between lists, of which about 1 ms is the timing itself. No single program is worth much alone.

**Lead: Reflex, on by default, may leave the card idle.** In the default runs the driver reports the card active 89% of the frame while the update thread sleeps for 24 to 37 ms. `reflex.rs` drops the sleep only below 88% and notes that the sleep itself leaves gaps, so a card at its limit reads about 90%. The run above, with Reflex off, had the card at work for about 93% of the frame by timestamps, a different measure, so this proves nothing yet. The test switches Reflex off and on in one session. The picture does not change. Input delay may rise, by an amount not measured, so a default change would need the player's word on how it feels. An earlier sweep saw frames rise from 47 to 62 ms after Reflex went on and off again; the test's stretches show whether that returns.

**Tested: Reflex is not it.** Off and on in one session, camera still, eight passes, no fault: off is 0.28 ms slower, give or take 0.20, and less even (3.2 ms spread against 2.0). The time moves from Reflex's sleep into the present. So the 11% is not time a frame can use. The rise to 62 ms seen once did not come back. Reflex stays on.

On the default settings, one timed minute, 56.5 ms a frame: draws 23.1 ms, compute 17.6 ms, DLSS 5.8 ms, the layer's other work 2.8 ms.

### The layer's own work: what it is done for

The layer's own work besides DLSS costs about 2.8 ms of a 56.5 ms frame, by the clocks: uploads into texture objects 0.71, copies back for the CPU 0.59, ray-tracing builds 0.57, depth twins 0.35 to 0.45, preludes 0.2, RCAS 0.19, the present's copy 0.13, position copies 0.08. That is the most it can give, and most of it is work the title asked for.

The clocks do not say which textures it is done for or whether it repeats, so nothing is changed yet. `LARP_CARD_TIMES` now adds a line that says so: each texture upload, copy back, depth twin copy and structure build by its shape, how often a frame, and for uploads how often the bytes are the last ones again, with or without a list writing the texture between. It runs only with the clocks. An upload can be left out only where the bytes are the same and nothing wrote the texture between. That line counts a list when it is recorded, not when it is sent, so it can find candidates but cannot prove one safe.

**Measured, default settings, camera still, one minute, about 58 ms a frame, no fault in the log.** (A first run could not be used for this: its report was cut at sixty rows, all but filled by copies back.) A frame:

| Work | What it is for | Repeats |
|---|---|---|
| Texture uploads, 18 copies, 4.4 MB, 0.70 ms | A 1920x1088 video the title plays, a new picture each frame: 3.1 MB | none |
| | A 128x72 texture kind with 7 levels, 14 times: 0.77 MB | 7 of 14 |
| | A 32x32x36 volume, once: 0.29 MB | always |
| Copies back, 33, 3.5 MB, 0.54 ms | Mostly water targets and region maps the title's CPU reads, and its readback buffers | not counted |
| Structure builds, 48, 0.51 ms | 44 are the title's updates of bottom structures, the rest top structures and a few new ones | not counted |
| Depth twins, 6, 0.43 ms | 1280x720, 1920x1080 and a 768x768 array of 3 | not counted |

**Nothing here is worth a change.** One batch holds 0.67 of the uploads' 0.70 ms, and 4.4 MB in that time is about 6 GB/s, so the cost is close to the bytes sent. By that rate all the repeats together (0.68 MB) are about 0.1 ms, 0.2% of a frame. That is an estimate from the bytes, not a test. It is below what a frame-rate test here can show (about 0.2 ms), and leaving uploads out needs proof that no list wrote the texture between. The 14 small uploads may also overwrite each other inside a batch; leaving those out would be safe without that proof, but they are at most 0.77 MB, so the gain is as small.

The other three kinds answer what the title asks for: its CPU reads the water, its rays need the updated structures, its shaders write the depth textures. Leaving any out could change behaviour or the picture.

The larger time is between the lists, not in the layer's work: see the card timing above.

### The card's idle time: what is known

Two timed minutes after the stray program was stopped, default settings, camera still (62 and 58 ms a frame, different views):

| Idle between lists | ms a frame |
|---|---|
| All of it, about 1.1 ms of that the timing itself | 7.5 to 8.0 |
| A submission not yet sent, one stretch a frame | 4.7 to 5.3 |
| Behind a wait for the copy queue, nearly all in one stretch a frame | 1.4 |

**Why prelude uploads were 6.7 ms slower.** About 50 MB go up each frame: 30 to the graphics heap, 15 of buffer objects, 6 of the rest. At about 6 GB/s, which is what the texture uploads above got on this PC (PCIe 3.0, 8 lanes), that is about 8 ms. The copy queue does it beside the drawing. The switch puts it on the graphics queue, in front of the drawing, and saves only the 1.4 ms wait. The sum fits the measured loss; it was not timed apart. So this does not get better with tuning on such a card, and it stays off.

**The Reflex result has a hole.** Reflex starts each frame just in time, and that leaves the stretch where nothing was sent. With it off the stretch was gone in an earlier timed run, yet frames were no shorter in the later on/off test. But the frame pacer lets no frame out under 50 ms in this scene: with Reflex off 32% of the frames sat at 50 ms, against 17% with it on, so a gain may have been held back. The card also read 98% busy against 94% at the same frame time, which leaves about 2.5 ms a frame of work or waiting unexplained; other programs on the card are one suspect.

**The answer: the idle time is not there to be won this way.** One session, camera still, no clocks running, four passes of each, against the default stretches on either side:

| Off | Change per frame | FPS | 1% low | Unevenness | Card busy | Frames at 50 ms |
|---|---|---|---|---|---|---|
| Nothing (default) | | 18.76 | 16.17 | 2.74 ms | 94.1% | 21% |
| Reflex | 0.46 ms slower, give or take 0.17 | 18.60 | 15.88 | 3.67 ms | 97.9% | 36% |
| Frame pacing | 0.31 ms slower, give or take 0.24 | 18.70 | 15.96 | 3.24 ms | 93.9% | 6% |
| Both | 0.40 ms slower, give or take 0.22 | 18.64 | 16.01 | 4.20 ms | 98.3% | 16% |

- The pacer was not hiding a gain: with both off frames were still longer, and less even. Both stay on.
- Other programs drew next to nothing in play (0.02% of the card at most), so they are not the reason either.
- With Reflex off the card fills its gaps and frames get no shorter. So its work takes longer when it comes without a gap. Why is not known; the time a card reports as busy also counts waits inside its work.
- Video memory (5.86 GB) and shared memory (1.25 GB) were the same in all four.
- What is left of the gaps is the 1.4 ms behind the copy queue, at most 2 to 3% of a frame, and this result makes it doubtful that all of it would come back.

### Next: does the same data go up again and again?

About 50 MB go to the card each frame. For buffer objects, `LARP_UNLOCK_SKIP_UNCHANGED` found 7.6 to 7.8 MB of it unchanged, with no gain in frame time that could be measured. For the 30 MB of the graphics heap it was never counted. `LARP_HEAP_REPEATS=1` counts it: every announcement is compared with the last bytes announced at its place, by 256 bytes and by kind of announcement. It leaves nothing out, slows the game while it runs, and is for diagnosis only.

**Yes, but leaving it out does not pay.** One run, no fault:

| Graphics heap, MB a frame | Sent | Same as before | In announcements wholly the same |
|---|---|---|---|
| Cache write-backs, standing still | 16.5 | 13.4 | 0.02 |
| Transient releases, standing still | 11.6 | 7.1 | 0.13 |
| Both, moving | 28.7 | 20.1 | 0.13 |

So 70 to 73% goes up again unchanged, but almost never as a whole announcement: the same and the changed bytes lie mixed. Every 256 bytes would have to be compared.

- **Cost.** A stand-in outside the game did the write-backs' share on one core of this PC: 7,568 pieces a frame, 81% the same, caches cold. Sending all took 1.2 ms, finding the repeats first 2.1 ms. That is about 0.9 ms more CPU a frame, and 42% more separate copies.
- **Gain, an estimate.** Leaving out 7.7 MB of buffer objects saved 0.35 ms, give or take 0.23. At that rate these 13.4 MB are worth about 0.6 ms, and all 20.5 MB about 0.9 ms.
- **Risk.** One byte wrongly taken as unchanged stays wrong on the card, and would show as a broken or flickering object.

The cost is about as large as the gain, on a PC whose CPU is at 92% here. Not built. It would be worth another look only if the title's own code could say which bytes it changed.

### Candidate: the INT8 upscaler

DLSS costs 5.8 ms on the defaults and 4.0 ms in the run with `LARP_DLSS_INT8=m-int8`. Timed alone, outside the game (`ngx_times_super_resolution`, 1280x720 to 1920x1080, medians):

| Asked for | ms |
|---|---|
| K, the default (twice) | 6.22, 6.24 |
| J | 6.18 |
| M | 6.21 |
| M-INT8 | 4.31 |

The pictures were then compared (`ngx_writes_super_resolution_pictures`: one detailed game picture, 36 jittered frames, still and moving sideways by 7 pixels a frame):

- **K, J and M come out equal bit for bit on the test PC.** One model runs whatever is asked for. NVIDIA's override files are on that PC, so the driver may choose it; that is not confirmed. On another PC K may be K, and then INT8 would change the model.
- M-INT8 differs from it by 0.4 of 255 levels on average (53 dB). About 60 of 1.8 million pixels differ by more than 8 levels, single ones by up to 39. It is as sharp, and as close to the source picture (31.43 against 31.39 dB still, 30.09 against 30.03 dB moving).

That fits the same model at lower precision, about 1.8 ms or 3% of a frame cheaper. It is not the identical picture, so it stays off by default. Not covered by the test: thin moving things, things coming out from behind others, water, rain and night. An in-game look comes first.

**In the game:** one timed minute with M-INT8 on the default settings: DLSS 4.34 ms a frame against 5.80 ms in the run without it, so about 1.5 ms less on the card. No fault in the log. The player then walked and drove and saw no difference. One run each; the whole frame's gain was not measured apart from the clocks. The first start with it was slower, because the pipeline manifest of the other setting does not count for it.

It stays off by default: the picture is not identical, and on other cards or drivers it may change the model. It is an option in the launcher already (DLSS INT8 Acceleration, "Preset M · Precision (INT8)").

`m-perf`, the faster variant (3.8 ms), is ruled out: it is less sharp (8.27 against 8.66 still, 7.65 against 8.16 moving) and 1.3% to 1.8% of pixels differ by more than 8 levels.

### Frame pacing with async compute: not settled

The view changed during this run (stretch averages from 3,484 to 10,100 draws), so most passes do not compare. The one pass with a steady view on both sides gave -0.03 ms with pacing off. That gives no sign of a hidden gain, but one pass is not proof. Async compute stays off.

### Late objects in new areas: missing ones waited behind variants

World geometry is left out until its pipeline is made. During play three workers make what draws ask for, first come first served. Two kinds shared that line: pipelines whose draws are left out meanwhile, and quad mask variants, whose base pipelines draw in their place (whole, or hidden at one pixel in four or fewer). In the first cold run, 229 of the logged pipelines were of the first kind, mostly 20 ms of work, and some waited up to 11.5 s. The 139 variants took 0.35 s at the median and up to 8 s each.

`LARP_MISSING_FIRST=1` makes the first kind first. One more worker makes only those, and only while a variant holds a worker. The asks from that run, replayed offline through the queue's own code:

| | Off | On |
|---|---|---|
| Missing: 90% made within | 3,146 ms | 98 ms |
| Missing: longest | 5,988 ms | 4,488 ms |
| Missing: all waits together | 141 s | 19 s |
| Variants: 90% made within | 6,502 ms | 6,502 ms |
| Variants: all waits together | 370 s | 368 s |

Limits: the log left out 908 late pipelines (it says at most 16 each 5 s), so the real line was longer; the replay has no title threads that make pipelines themselves; and the extra worker's effect on frame times is not measured. The longest wait is one slow compile, not the line. **Off by default, not yet run in the game.** In warm runs in the same folder most late pipelines took 10 to 40 ms and hardly queued, so there this does little: it is for first visits. No cache impact.

### Stutters in the recorded runs

About 137,000 recorded frames of play. A spike here is a frame 1.6 times the usual and 20 ms over it. Outside the setting sweeps and the film run most sessions have 6 to 27. The longest, 0.8 to 1.2 s, is the first world frame as the load ends. Most of the others come in the next 20 s, when the title sends two to three times its usual draws in one frame and the layer's translation of them is waited for. Later ones are rare. What the wait consists of is not logged in these runs, so nothing is changed.

## Roadmap

Ranked from the December 2026 audit. The GPU is the limit on the target machine, so CPU work ranks low.

1. Play one session on the 0.9.2 build and check it looks and behaves as before.
2. Close the 3 to 4 ms a frame the GPU stands idle for a submission not yet sent. The GPU time reports point to Reflex's sleep. Next: scored runs with it off and on, then a middle way that starts the tick a few ms earlier than the driver does and keeps most of the low input delay.
3. DLSS INT8 (`LARP_DLSS_INT8=m-int8`). About 2 to 3 ms less for the upscale in isolation; the game run and picture check are still open. The automatic setting only covers Performance and Ultra Performance, not Quality.
4. `LARP_PRELUDE_UPLOADS=all`: removes waits on the copy queue. Needs a check for wrong geometry.
5. `LARP_SL_REFLEX_MARKERS_OPT=1`: lets the driver time its sleep by the frame markers and keeps Reflex on. Do not test with `LARP_SL_REFLEX_SLEEP=0`: the driver's mode stays on and may block inside `Present` instead.
6. `LARP_FRAME_PACING=0`: adaptive pacing is new, on by default and has no exemption for a GPU-bound game.
7. `--stream-budget 4000`: leaves the title's category budgets whole on Series S. Watch headroom and refusals.
8. Shorten the wait for late pipelines. In new areas it is the queue: see `LARP_MISSING_FIRST` above, which needs one look in the game. In warm areas it is the driver.
9. `LARP_KEPT_MIPS_MB=512`: the kept-texture cache turned over constantly with memory to spare.
10. Refused thread creation: done, except the controller poll thread. Without it there is no input, so a refusal at the start still ends the run.

Items 3 to 7 and 9 are switches that already exist. Change one at a time, alternate the order and take at least three runs a side before moving a default.

## Decided against

- **Holding presents for unmet waits** (from the compatibility branch). It can return an error the title may not handle, and it removes a release that one title thread depends on. Count forced releases first.
- **Per-application cache folders.** They would orphan existing shader caches.
- **Dropping the category cap under Wine on NVIDIA.** Upstream records driver failures without it.
- **DLSS presets E and F.** Measured no faster than K with the shipped runtime.
- **Five translation workers.** The 0.8.1 pair was mixed. Keep Auto.

## Known issues

- Depth-tested world geometry, including indirect mesh draws, is skipped until its pipeline is made. This is deliberate: waiting would stop the frame. Pipelines drawn before are loaded at the next start, so a warm run only skips what no earlier run drew. `LARP_WAIT_PIPELINES=1` waits instead, for tests.
- Cache impact against stock 0.9.2: `draw.rs` is part of the identity of inlined shader variants, so the first start of a Cider build derives those again. Pipeline blobs and translated shaders are kept. Leave `pipeline.rs` alone where possible: an older variant cache is keyed by its text.
- NVIDIA's own shader cache belongs to the folder the program runs from. A copied or moved build starts without it. In a small compute test a pipeline of 2 ms took 143 ms with its blob from a copied folder, and over a second without. Warm up each folder once and do not compare a copied cache with an original.
- The replacement shaders are pinned to DXC 1.8.2502.8, the version Microsoft publishes. Upstream used 1.8.2502.11, which is not on the release page or NuGet. In the 72 files that could be compared the instructions are the same and only the version text differs. The host knows the road and shadow programs from both. The Windows Kits' 1.9.2602 also changes shader metadata: do not use it. Leave the retired shaders out of a staged build, as `scripts/build-release.ps1` does.
- Local builds have no profile-guided optimisation. Never compare one with a stock release.
- The storage path change matters less on 0.9.2, which no longer stores zlib data by default.

---

# History: the 0.8.1 line

Everything below was written for 0.8.1 on `vanta-dev`. File references may have moved.

This local performance fork starts at the supplied VODKA 0.8.1 snapshot. The reference branch is `vodka-0.8.1` at `3d10768625990d24e7ecec6ccf404513ceb844de`. Work proceeds on `vanta-dev`. The import identifies these files, without claiming an upstream Git revision. The upstream README, original notices and GPL terms remain in place.

## Phase 1 decision

The target is a stable 30 **rendered** FPS (33.33 ms) and approximately 25 FPS (40 ms) in heavy scenes. No new cap. Keep the player's picture settings, detail, effects and output resolution fixed. Record frame generation separately. A faster run with missing draws, coarser texture requests, changed camera, reduced effects or an unexplained visual difference fails.

The original source and build are preserved. The private baseline now includes a default-settings cold launch and two restarts on one cache. Both restarts had some new shader work. These observations support further diagnostics. Fully warm repeats, matched rendering and visual checks remain outstanding for any performance claim. Keep machine measurements and player files outside Git.

## Upload memory diagnostic

The first Cider change adds counters only. It leaves allocation, retention limits, locks on the allocation path, fences and graphics settings unchanged. In a diagnostic run, set the existing `LARP_MEM_LOG=1` to emit a snapshot alongside the detailed memory log. Omit the setting in ordinary play and timed comparisons. The launcher needs no new preference. The original release and the instrumented build must use separate cache directories. An executable change affects the startup manifest.

In `heaps.rs`, the sampler attempts the upload pool lock without waiting. It reads heap sizes, free byte counts and empty timestamps, then releases the lock before logging. It skips absent slots and reports an unavailable sample if the pool is busy. `hostmem.rs` invokes it only from the explicit memory log path. There are no per-allocation counters or new driver calls.

| Snapshot field | Interpretation |
| --- | --- |
| `capacity_bytes` | Total size of upload heaps currently in the pool, in PC memory |
| `free_in_use_bytes` | Free ranges in heaps that still contain live placements |
| `spares`, `spare_bytes` | Count and capacity of fully empty heaps |
| `idle_spare_bytes` | Portion of spare capacity empty for at least `idle_ms`, using the existing trim interval |
| `reserve_limit` | Current reserve policy observed near the snapshot |

Subtract the free ranges and spare capacity from total capacity to estimate occupied bytes. Idle spare bytes are already included in spare capacity. Counters exclude committed fallback buffers, deferred destruction and other heap kinds. A retained empty heap can prevent future allocation costs. Before changing its lifetime, measure reuse, growth, peak memory and tail latency in like-for-like runs.

The focused tests `upload_snapshot_separates_holes_and_retained_heaps` and `upload_snapshot_skips_a_busy_pool_instead_of_reporting_zero` cover empty and missing slots, the idle threshold, reuse and a busy lock. To reverse the diagnostic, remove the explicit logging call and the associated sampler and tests. No cache format or persistent setting changes.

## Trace through 0.8.1

Paths below are relative to `crates/larp-gpu/src` unless otherwise specified.

| Area | What already happens | What to check first |
| --- | --- | --- |
| Settings | `launcher/src/pages/settings/` and `launcher/src-tauri/src/process/environment.rs` feed the child. `crates/larp-game/src/settings.rs` defines choices. Environment pins can outrank settings.ini in `crates/larp-hle/src/settings.rs`, which also handles F10. The standalone CLI adds console, card and streaming options in `apps/larp/src/main.rs`. | Compare effective environment, child arguments, F10 and persisted choices. Series S and X have different memory pools. Record actual output and internal dimensions as well as preset names. |
| GPU budget | `host.rs::video_memory` queries local and nonlocal DXGI budget and usage. `cardmem.rs::refresh_look` samples per frame or after 50 ms. An explicit lower launch budget wins. The working target leaves max(160 MiB, budget / 32). Zero or unavailable budget gives no usable pressure signal. | Preserve distinct physical VRAM, process allowance, usage, shared GPU memory, physical RAM and commit counters. `tight_budget` latches the first usable class below 10 GiB. Its consumers can diverge from live headroom. Do not change lifetime or aliasing policy midstream. |
| Texture heaps | `texheap.rs`, `d3d12ma/shim.cpp` under the GPU crate, `mips.rs` and `mips/maintenance.rs` implement placed pools, 32/64/128 MiB launch blocks, a bounded retained texture store and worker compaction. | Compare per-pool stranded space against requested allocation sizes. A sum of holes is not necessarily usable. Track moves, failures, reuse and concurrent old/new copies. |
| Buffers and fences | `heaps.rs` reuses placed ranges, trims spares under RAM and card pressure and watches shared usage. `ownedslab.rs` clears reused ranges. `staging.rs` reuses 16 MiB upload arenas after pending cuts and the highest submission finish. `copyback.rs` tracks deferred reads. | Separate reserved, live, idle and retiring bytes. Never add overlapping logical copies and slab totals. Check reclaim delay, allocations after reclaim and copy waits. |
| Residency and descriptors | `residency.rs` retains pending resources, waits once per queue and settles in-place descriptor writes. `descriptor/stage.rs` caches views and protects old slots through list completion. `descriptor/host.rs` tracks generations and change sets. | Check paging wait duration, staged slot pressure and retirement tails before proposing changes. Preserve every queue, descriptor and reuse fence. |
| Streaming | `pager.rs` uses a buddy arena, warm blocks and elastic admission. `crates/larp-hle/src/modules/dstorage.rs` provides priority lanes, decoded data caching and pressure signals. `mips.rs` uses generation handles, detiling, uploads and reuse. | Correlate queue age, category refusals, duplicate reads, upload bursts, promotion delay and actual requested/resident detail with traversal stalls. |
| Scheduling and submission | `apps/larp/src/subrender.rs` distributes rendering work dynamically. `pipeline/make.rs` distinguishes startup, memory pressure and in-world concurrency. `list/thin.rs`, `host/sendprep.rs` and `queues.rs` defer recording, send ready groups and support async compute. | Check runnable vs blocked time, outstanding lists, audio starvation, fence progress and GPU idle gaps. Worker counts during startup are not sustained gameplay concurrency. |
| Shaders | `shader_cache.rs` keys translations by verified output or translator fingerprint. `pipeline/blobs.rs` persists driver blobs. `pipeline/manifest.rs` skips known work under a matching build and settings identity. | Track hits, refusals, late creations and pending writes separately. A rebuilt executable may miss the startup manifest while reusing translations and blobs. Never clear the player cache. |

## Quality conflicts already in the baseline

1. `pager.rs::auto_category_target` on Windows with nonzero dedicated memory below 10 GiB uses half of min(process budget, dedicated capacity), capped at 3600 MiB and rounded down to 64 KiB. `lower_categories` can constrain category targets even when the total admission pool stays native. This can affect the title's own detail choices.
2. `cardmem.rs::band_drop` takes the larger of the player's texture drop and a pressure table. `apps/larp/src/hooks.rs::stream_band` subtracts it from the title request. Level 1 can lower band 1, level 2 also affects band 2, and levels 3–4 can affect the nearest band. `Full` alone cannot guarantee original requests. An elevated level alone does not prove visible damage.
3. The pressure state is also used for nonvisual memory decisions. Preserve detection and the elastic pool. Removing all pressure handling risks admission retries and missing assets. Separate quality selection from reclaim policy, measure refused loads and compare actual detail with the title request. Verify the controls in both the launcher and F10.
4. `dlss.rs::resolved_scale` has a Series S compatibility guard for unsupported native and near-native modes. It can substitute Quality and report the fallback. Record the resolved backend and dimensions. Never treat a fallback as an equivalent sample. F10 and `frame.rs` also distinguish a saved cap from the title's active interval.

## Ranked work and acceptance gates

| Phase | First experiment | Evidence needed to keep it |
| --- | --- | --- |
| 1. Establish baseline | Freeze the unmodified executable, runtime dependencies, fixture and profile. Collect cold and warm data separately on a quiet scene and demanding traversal. | Three complete repeats per condition, startup isolated, timestamps, raw frame coverage, memory and load counters. Record absent sensors and rejected attempts. |
| 2. Memory stability | First compare idle upload retention with physical and shared headroom, then examine per-pool fragmentation and copy slab growth. Reuse existing pressure signals. Separate automatic texture demotion and category scaling from explicit player choices as independent changes. | Fewer stranded or retained bytes without extra allocation churn, missing resources, retry storms, detail loss or worse tail times. Test zero budget, budget drops, recovery and in-flight leases. |
| 3. Frame consistency | Align long intervals with hard faults, queue starvation, wait times, presentation and streaming. Distinguish repeated slow frames from isolated stalls. | Fewer >50 and >100 ms intervals per minute and better p99 / p99.9 on the affected route, with no slowdown elsewhere. |
| 4. CPU scheduling | On 6C/12T, compare Auto against one fewer deferred translation worker. Keep title recording workers fixed. Test other worker pools separately only if queues support it. | Lower CPU stalls with no audio starvation, late compilation or worse GPU occupancy. Recheck other core counts. |
| 5. Texture streaming | Measure redundant requests and fence-safe reuse before changing queue order. | Same requested detail, no late textures or extra duplication. Inspect fast traversal and camera turns. |
| 6. Shader and pipeline efficiency | Trace misses and duplicate creations separately in offline preparation, first play and warm restart. | Include cache compatibility, startup duration, in-world waits and identical shader output. |
| 7. GPU work | Inspect submission gaps, barriers and descriptor cost using an independent diagnostic run. | Require a measured bottleneck and matched visual evidence. Preserve ordering, transitions and synchronization. |

Each candidate gets one reversible change, a focused test, a fresh build identity, and alternating A/B runs against the control. Report individual samples, medians and spread. Separate untimed A/A/B visual runs cover indoor shadows, day and night, fast driving and rain. Inspect original frames, local differences and motion. No default changes from a microbenchmark. See [the performance guide](docs/development/performance.md), [cache guide](docs/development/shader-cache.md) and [visual procedure](docs/visual-regression.md). Local manual routes are exploratory and cannot satisfy the project's sealed VIrage release checks.

## Scheduling experiment

The first private timing diagnostic has a verified warm startup. Its queue timestamps and deferred-list logs affect timing. Keep these diagnostics separate from paired trials. Review both sustained frame time and isolated stalls. A graphics queue average over the target budget limits what a scheduling change can achieve.

The original plan to go from six to five recording workers has a confounder. In `apps/larp/src/subrender.rs`, five selects the built-in path and bypasses the added-thread patch to the title's async-compute switch. Keep that setting on Auto in both runs. Instead, compare the existing automatic translation pool with `LARP_THIN_THREADS=5` in the candidate process only. `crates/larp-gpu/src/list/thin.rs` resolves this count independently. `pipeline/manifest.rs` treats it as runtime-only. Both arms use the same executable and warm cache. No rebuild, persistent preference, graphics override or synchronization change is required.

Record both pool counts, spawn failures, cache state, rendering warnings, frame-time tails and deferred wait times. Verify fixed input, driver, settings and effective resolution. One fewer worker may ease contention or lengthen command preparation. Retain Auto pending repeatable performance and visual checks.

The first private A/B pair showed mixed results. Five translators had a higher average, longer deferred waits in every shared driving window and a worse 0.1% low. Cache contents and scene load also differed. Keep Auto. The worker override remains private to the benchmark process.

## Phase 5 · Share archive paths across queued writes

In `crates/larp-hle/src/modules/dstorage/store.rs`, the writer used to clone the entire lowercased path into a new allocation for every queued cache entry. Multiple decoded blocks often refer to the same archive. `FileId::queued_path` now initializes one immutable `Arc<str>` on the first queued write from an open file. Later requests clone the reference. A `OnceLock` coordinates concurrent first writes before taking the queue mutex. A hit or a read-only open requires no shared string allocation.

Queue entries can outlive the source file without holding its handle. The writer still serializes the complete path and validates the same key, path, byte lengths and CRC. There is no change to payload ownership, decoding, staging limits, draw order, synchronization, mip selection or quality. The decoded store format and identity stay unchanged. The executable has a new build identity, so keep its startup manifest separate from those for earlier binaries.

The tradeoff is a small field per open file plus a reference count and a second path retained after the first write. A single write can use more bytes. This is a candidate allocation improvement for repeated writes. No gameplay gain has been established. `queued_writes_share_the_path_and_survive_file_close` checks sharing, handle lifetime, release, round-trip data and the read-only path. To reverse this change in isolation, restore the owned entry path, remove the lazy path field and helper, and undo the corresponding test changes in `store.rs`.
