# Pixel-art reference games for Doug: sources, numbers, rules

Researched 2026-12-20. Every fact has a URL. Labels used:

- **[primary]**: a developer said or wrote it (interview, dev blog, postmortem, crowdfunding update).
- **[secondary]**: a trusted outlet's own description, a review, or a reference work.
- **[community]**: fan wiki, modding forum or Steam thread. Treat it as a lead, not as fact.
- **[unverified]**: a search-result summary of a page I could not open, or something you can see in the game but no source states.

**Overall caveat:** for most of these games, frame counts and sprite heights are **not published anywhere trustworthy**. Interviews talk about pipeline and intent, not numbers. Where no number is given below, none was found, and none has been invented. Doug should treat the numbers it uses as its own targets, not as measurements of the games.

The seven references were chosen by the project owner: Castlevania: Symphony of the Night, Blasphemous 1 and 2, Dead Cells, Katana ZERO, Final Fantasy Tactics, the Kingdom series and Sea of Stars. They set a quality and technique bar only: every Doug design, palette and name is original.

---

## 1. Castlevania: Symphony of the Night (Konami, PS1, 1997)

**Resolution**
- The sources disagree. A PS1 resolution spreadsheet lists **256×240** [community] (https://docs.google.com/spreadsheets/d/1UgysgrgqbiIlyHIiwCxVoWMu1bwgO2OBlDO1ORpsi78). A VGMuseum porting document says it is "most likely the lowest resolution available to the Playstation, 256 x 224" [community] (https://www.vgmuseum.com/mrp/cv-sotn/documents/nocturne-port.htm).
- Hardware limits: the PS1 GPU supports horizontal widths of 256, 320, 384, 512 and 640, and heights of 240 (NTSC) or 256 (PAL). Textures can use 4-bit CLUT (16 colours), 8-bit CLUT (256 colours) or 15-bit direct colour [secondary] (https://martink-rsa.github.io/bitmapped/presets/ps1). **No source says which CLUT depth SOTN's sprites use.**

**Palette and lighting**
- Palettes live in VRAM and are swapped. TCRF documents a variant of a character's standard palette "with an electric blue where a red usually is" [community] (https://new.tcrf.net/Talk:Castlevania:_Symphony_of_the_Night).
- Lighting is painted into the sprites, not dynamic. This is visible in the game; the hardware had no normal-mapped 2D lighting [unverified].

**Art direction**
- Ayami Kojima's paintings defined the look. The team wanted her illustration style and atmosphere; the sprites were made by other artists [secondary] (https://en.wikipedia.org/wiki/Ayami_Kojima; https://www.timeextension.com/features/flashback-making-a-monster-the-many-influences-behind-castlevanias-alucard).

**Animation**
- No primary source on frame counts or pipeline was found.
- Igarashi (assistant director) on 2D animation: "there's a certain way animation works in 2D, but if you do it in hi-res, it doesn't work" [primary] (https://www.gamedeveloper.com/game-platforms/q-a-i-castlevania-i-s-igarashi-wants-revenge).
- Observable in the game but unsourced [unverified]: the lead leaves translucent afterimage trails when dashing; long coats and capes trail behind him (secondary motion); there are many weapon swing types with distinct arcs.

**Defining techniques (as rules)**
1. Lighting is painted per sprite with a consistent upper-front light. No runtime lighting is needed for quality.
2. Gothic silhouettes: a long cape or coat adds a secondary-motion mass behind the body.
3. Translucent afterimages show speed, instead of smearing every frame [unverified: observed].
4. Palette swaps make variants of the same sprite [community].

**Tools**
- Unknown. These were 1990s in-house tools.

---

## 2. Blasphemous (2019) and Blasphemous II (2023), The Game Kitchen

**Resolution**
- A Steam forum reply says **640×360** native ("any multiples of that like 1080p are pixel perfect") [community/unverified] (https://steamcommunity.com/app/774361/discussions/0/1629663905415486559).
- The Switch version runs at 1080p docked and 720p handheld [secondary] (https://ds.nintendolife.com/reviews/switch-eshop/blasphemous). Both are integer multiples of 640×360.

**Sprite height**
- Not found. No source gives the Penitent One's height in pixels.

**Philosophy**
- The team wanted to be "very 'purist' about the pixel art style", which imposed limits they compared to games from 25 years earlier [secondary, quoting the developer] (https://www.hollywoodreporter.com/heat-vision/blasphemous-designer-purist-approach-games-pixel-art-style-1238370).
- Enrique Cabeza (art director) on the hardest part: "the animations, made following tradition and avoiding any other technique", for example bones [secondary, Italian] (https://www.tomshw.it/videogioco/the-art-of-pixel-pixel-art/la-ricerca-della-perfezione).

**Influences**
- Games: Castlevania, Dark Souls, Ghouls 'n Ghosts, Demon's Crest.
- Painters: "Francisco de Goya, Murillo and Velazquez" [primary] (https://pczone.co.uk/?p=12693).
- Cabeza taught himself pixel art to make the first mockups [primary] (same URL).

**Animation pipeline** [primary, Kickstarter update; read via search-result text because the page returned 403] (https://www.kickstarter.com/projects/828401966/blasphemous-dark-and-brutal-2d-non-linear-platform/posts/1899193)
1. Fix the **standing pose, style and palette** first.
2. A concept artist (Juan Miguel) draws **rough black-pencil animation drafts**.
3. Pixel artists (Raúl, Andrey) redo it frame by frame. "When the animations are on point with the expressions… all that is left is pixel by pixel, handcrafted animation".
4. Programmers implement the sprite animations in Unity.

**Other animation facts**
- Not rotoscoped. Nine artists worked on the game, three of them on pixel animation [primary, Reddit AMA, read via search result; page blocked] (https://www.reddit.com/r/NintendoSwitch/comments/d2af0j/hey_were_the_game_kitchen_the_team_behind/).
- Raúl Vivar's time-lapses show new frames being made **by editing existing frames**, which allows "rapid iteration". A second video covers VFX [secondary] (https://www.gameanim.com/2021/02/19/blasphemous-pixel-art-animation-time-lapses/).
- The few hand-painted pixel cutscenes were "very hard to make" [primary] (https://www.gamereactor.eu/the-game-kitchen-on-blasphemous-ambiguous-story/).
- Credited roles include an animator (Óscar "Daeron" Mardones), scenery pixel artists, and Jesús "Nerkin" Campos as concept and environment artist [primary] (https://blasphemous.backerkit.com/hosted_preorders/project_updates?page=4).
- Blasphemous II reused **no** assets from the first game, rebuilt the Unity codebase, and added fully animated cutscenes [primary] (https://www.gamedeveloper.com/design/making-huge-genre-specific-swings-in-blasphemous-ii).
- Blasphemous II dev diary #7, "Bringing the Pixel to Life", is the artists' own video on environments and animation. I could not watch it; it is worth watching (https://gonintendo.com/contents/28532-blasphemous-ii-dev-diary-7-bringing-the-pixel-to-life).

**Related team practice: Ninja Gaiden: Ragebound** (The Game Kitchen, same artists) [primary] (https://blog.playstation.com/2025/07/24/a-behind-the-scenes-look-at-ninja-gaiden-ragebounds-art-direction/)
- Each environment gets "precise color palettes".
- Characters must stand out clearly from backgrounds.
- Silhouettes must convey danger quickly because "fine details can easily be lost".
- Secondary motion such as a fluttering scarf.

**Frame counts, timings, palettes, outlines**
- Not found in any source.
- Visible in the game but unsourced [unverified]: dark, desaturated ramps, with highlights warm and shadows cool or purple; mostly coloured (not black) outlines; heavy painted blood VFX; long anticipation on heavy attacks.

**Defining techniques (as rules)**
1. Every frame is drawn by hand. No runtime bone deformation or rotation of pixel art. A new frame is an edit of the previous one, not a fresh drawing.
2. Lock pose, palette and style in one standing pose before animating anything.
3. Draw rough animation first, then pixel it. Expression (the key poses) comes before pixel polish.
4. Baroque, painterly ramps with a limited palette per environment. The character must contrast with the background.
5. VFX (blood, impacts) are a separate animated layer, drawn with the same pixel discipline.

**Tools**
- Unity. HackNPlan for tasks [primary] (backerkit URL above). The drawing tools were not named in any source.

---

## 3. Dead Cells (Motion Twin / Evil Empire, 2018)

**Sprite height**
- "the ingame height of the character will only be **50 pixels**" [primary, Thomas Vasseur] (https://www.gamedeveloper.com/production/art-design-deep-dive-using-a-3d-pipeline-for-2d-animation-in-i-dead-cells-i-).

**Pipeline** [primary, same article]
1. Draw a 2D pixel-art model sheet.
2. Model the character and skeleton in 3ds Max and export as FBX.
3. A homebrew tool renders the mesh "in a very small size and **without antialiasing**".
4. Export each frame as a PNG **plus its normal map**; a toon shader in the game gives the volume.
5. Animation is keyframed. Interpolation frames are added **only before or after the keys, not between them**: strong poses, with easing around them.
6. "VFX supply much of the sense of movement, impact and strength."

**Pipeline notes**
- Retakes are cheap: re-timing an attack took less time than uploading the GIFs. Armour and old models are reused for new monsters.
- Known flaw: "we still haven't found any solution for **flickering pixels**". Detail is traded for speed.
- Developers on Steam: most animations are 3D pre-rendered with a pixel-art shader, and some simple ones are hand-made [community/primary] (https://steamcommunity.com/app/588650/discussions/0/1291817208492158139).
- The ScarKrow prototype ran its animations at 30 fps [primary, Vasseur article]. No fps is given for Dead Cells itself.

**Colour and lighting** [primary, Gwenaël Massé with Vasseur] (https://www.gamedeveloper.com/production/art-design-deep-dive-giving-back-colors-to-cryptic-worlds-in-i-dead-cells-i-)
- The palette is saturated: "we focus almost exclusively on increasing the saturation of the **midtones**".
- Interior biomes use complementary schemes. Outdoor biomes use analogous schemes for depth.
- Parallax art is painted in **greyscale, then coloured with a gradient map**. Swapping the gradient map re-themes a biome; one biome was recoloured from orange to blue.
- **Readability rule:** enemies, projectiles and spells get "high levels of saturation, contrast and brightness". Backgrounds and collisions contrast strongly.
- **Normal maps were painted by hand** in Photoshop, because plug-ins looked "too flat, blurry or with an emboss effect".

**Open-source take on the same idea**
- Dan Moran's analysis of the normal-mapped sprite pipeline, with code at GitHub Broxxar/PixelArtPipeline [secondary] (https://80.lv/articles/case-study-dead-cells-character-art-pipeline).

**Not found**
- Colour counts, outline rules, frame counts per move, hit-stop values.

**Defining techniques (as rules)**
1. Render poses from a rig at final size with no anti-aliasing, then fix up by hand.
2. Timing comes from strong key poses, with easing frames only next to the keys. Fast actions are almost all key poses.
3. Effects sell impact. The body animation stays cheap.
4. Saturate midtones. Threats must be the most saturated and brightest things on screen.
5. Every sprite frame has a normal map, and the engine lights it.
6. A biome palette is a gradient map over greyscale art.

**Tools**
- 3ds Max, a homebrew renderer, Photoshop for normal maps, and a homemade tuning tool [primary].

---

## 4. Katana ZERO (Askiisoft / Justin Stander, 2019)

**Engine**
- GameMaker Studio 2. Developed over about six years [secondary] (https://en.wikipedia.org/wiki/Katana_Zero).

**Art team**
- Stander: "Finding high quality pixel artists and getting them to stick with your project is extremely difficult". The credits list many additional artists [primary] (https://www.mcvuk.com/business-news/askiisoft-katana-zero/).
- He used a **neon lighting effect to blend mismatched assets and styles** [primary, same URL]. This lighting acts as a cohesion layer over sprites drawn by several artists.

**Look and animation**
- Reviews praise "delicate animation" and say "shaders and lighting make the art look far more vibrant" [secondary] (https://www.gamespot.com/reviews/katana-zero-review-slow-motion-for-me/1900-6417126/; https://www.pcgamer.com/katana-zero-review/).
- Slow motion is a core mechanic [secondary] (same reviews).
- A 2026 foro3d article claims the sprites were drawn in Aseprite. It reads as analysis, not an interview [unverified] (https://foro3d.com/en/2026/mayo/katana-zero-pixel-art-neon-y-distorsion-vhs-en-gamemaker-studio-2.html).
- Not found: resolution (640×360 is often repeated, but I found no attributable source), sprite height, frame counts.
- Visible in the game but unsourced [unverified]: one-hit kills with a large single-frame slash arc VFX, screen-shake, hit-stop, rewind/VHS post effects, afterimage trails in slow motion, and a flip/roll with tumbling frames.

**Defining techniques (as rules)**
1. A global lighting or colour-grade pass (neon rim and fill) unifies sprites by different hands. Lighting is part of style consistency.
2. An attack is a short body animation plus a big VFX arc. The arc carries the hit.
3. Time effects (slow motion, rewind) are engine-side, so sprite timing must stay readable at reduced speed.
4. Post effects (VHS distortion, chromatic shift) sit on top of a crisp pixel layer and never inside sprites [unverified: observed].

**Tools**
- GameMaker Studio 2 [secondary]. Aseprite is likely but unverified.

---

## 5. Final Fantasy Tactics (Square, PS1, 1997)

**Resolution**
- The PS1 renders at "**256×240**, the same as the NES and SNES" [secondary] (https://www.hardcoregaming101.net/final-fantasy-tactics/).
- Maps are rotatable 3D polygons; characters are sprites [secondary] (same URL).

**Design**
- Akihiko Yoshida designed the characters, with "an odd cuteness to them, particularly since they lack noses" [secondary] (same URL).
- There are "over forty" costume designs: twenty base jobs, two genders [secondary].
- The concept art was more detailed than the sprites could show [secondary] (https://www.cbr.com/10-pieces-of-concept-art-from-final-fantasy-tactics-that-show-us-what-could-have-been/).

**Palette** [community, modding documentation]
- Sprite palettes are shown as rows of **16 colours**.
- Each sprite has 8 unit palettes (team or variant) plus 8 matching portrait palettes. Swapping a palette is "the only kind [of edit] that will result in a perfect change".
- Hair often shares colours with skin, "which is why almost every unit in the game is blonde" (https://ffhacktics.com/smf/index.php?msg=14942; https://ffhacktics.com/smf/index.php?msg=2037).
- The 2025 remaster's alternative colour schemes depended on "a clever workaround" in the original graphics system [secondary] (https://automaton-media.com/en/news/final-fantasy-tactics-the-ivalice-chronicles-alternative-character-color-schemes-were-only-possible-due-to-a-clever-workaround-from-the-original-games-graphic-system/).
- The Ivalice Chronicles (2025) repainted the sprites "with a slight dithering filter applied" [secondary] (HG101 URL above).

**Animation**
- No frame counts were found.
- Visible in the game but unsourced [unverified]: units are drawn in two diagonal facings (front and back), mirrored for the other two. Cycles are short, a few frames each. Spells are the big animations.

**Defining techniques (as rules)**
1. Fixed 16-colour palette rows per unit. Team and job variants are palette rows, not new art. Design ramps so that shared indices (for example hair and skin) stay legible in every row.
2. Chibi proportions with no nose. Readable at tiny size on an isometric board.
3. Draw two facings and mirror them.
4. Sprites on 3D maps: the sprite stays pixel-crisp; the world rotates, the sprite never does.

**Tools**
- Unknown, in-house.

---

## 6. The Kingdom series (Noio, Licorice, Raw Fury, Coatsink): Kingdom (Classic), New Lands, Two Crowns, Eighties

**Origins and team**
- The browser game began as Thomas van den Berg's project to **learn horse animation**, "a little animated pixel art world" [primary] (https://80.lv/articles/kingdom-how-2-guys-created-a-side-scrolling-strategy).

**Why pixel art, and how it reads** [primary, van den Berg] (https://www.gamedeveloper.com/design/-i-kingdom-two-crowns-i-and-the-practical-intersection-of-pixel-art-and-roguelike-design)
- "I used pixel art because it is fun to learn and make, and it is economical… the shortest possible path between sketch/production/in-engine."
- He likes the "impressionist" feel, because "The viewer fills in the details with their imagination."
- Problems he names: rotating pixel art causes aliasing; pixel art "does not let itself be scaled to arbitrary sizes (without losing consistency)", which made fonts and UI hard.
- For Two Crowns: "we never once considered moving away from pixel art. For us it is part of the DNA."

**Engine-side cohesion** [primary] (80.lv "how 2 guys" URL)
- "Kingdom's art is rough, but it's **consistently rough** and the engine glues it together with lighting and FX."
- Low-resolution rendering means "Realtime lights, reflections, and other shader-based effects are no obstacle at all."

**Look**
- Reviews single out the real-time lighting and the always-present foreground **water reflection**.
- Animated scenery such as trees has "an intentionally low number of frames" [secondary] (https://nintendolife.com/reviews/switch-eshop/kingdom_two_crowns).
- Norse Lands: environment art by Franek Nowotniak, shaded with "big, chunky clusters" [secondary] (https://www.retronator.com/post/670178501621678080/kingdom-norse-lands).
- Two Crowns credits Maarten Boot as Art and Animation Lead [community] (https://kingdomthegame.fandom.com/wiki/Credits_(Two_Crowns)).

**Van den Berg's later 3D-pixel rules** (Cloud Gardens / Birch Tree Forest) [primary] (https://80.lv/articles/kingdom-developer-on-creating-pixel-environments/)
- "pixels should align with geometry" and "pixels should be the same size across the model".
- Water reflections come from a camera rendering the scene from below.

**Not found**
- Resolution, sprite heights, palette counts, frame counts.

**Defining techniques (as rules)**
1. Small, rough sprites with **few frames**, unified by a strong global lighting, colour-grade and reflection pass. The image is impressionist, not detailed.
2. Never rotate or scale pixel art at runtime. Keep one pixel size everywhere (no mixels).
3. Chunky shading clusters: big flat shapes, no noise.
4. Sky and time-of-day colour drives the mood; the sprites are lit by the scene.
5. A reflection layer (water) mirrors sprites with ripple distortion.

**Tools**
- Unity. Photoshop and Blender (PixPaint) in later projects [primary, 80.lv 2023].

---

## 7. Sea of Stars (Sabotage Studio, 2023)

**Pipeline** [primary, Thierry Boulanger] (https://screenrant.com/sea-stars-interview-thierry-boulanger/)
1. A written brief per act.
2. Illustrations by concept artist Bryce Kho.
3. Turnaround sheets for enemies "so we can get the proportions, the colors, and everything", plus action sheets for special attacks.
4. A kickoff meeting with the animators about each character's behaviour and tone.
5. The animators make "the pixel design outline, just the idle frames turnaround".
6. Animation of the required states.
7. Gameplay code, then balancing.

**Required states per combat character**
- Walk, combat idle, a hurt frame, attacks.
- Attacks and specials have stricter specs because **timed-hit gameplay depends on their timing** [primary].

**Hand-made pixel art and team**
- Big pieces are hand-pixelled: "the pixel art is point by point". Two giant throw/catch animations "took over a month, each of them" [primary].
- "animation is for sure the biggest corner of the studio". The studio grew about four times larger after The Messenger [primary].

**Lighting**
- Dynamic lighting "gave volume to the environment". It outlines objects for readability and guides players towards doors [primary, ScreenRant].
- It is built on a **custom render pipeline** ("Full-on dynamic lighting") [primary] (https://blog.playstation.com/?p=366730).
- Day and night can be switched at will [secondary] (https://mobilesyrup.com/2023/09/11/sea-of-stars-level-design-sabotage-studio-thierry-boulanger-interview/).
- Lighting engineer Jeakim Hamel has worked on it since 2018 [unverified: search summary].
- Engine: Unity. The level "gym" prototypes are a primary statement.
- No published source says whether the sprites have normal maps [unverified].

**Not found**
- Resolution, sprite heights, frame counts, colour counts.

**Combat timing**
- Pressing the button in sync with the animation raises damage dealt and lowers damage taken [primary] (PlayStation Blog URL above).

**Defining techniques (as rules)**
1. Concept, then turnaround, then pixel outline plus idle turnaround: lock the model in idle before any action.
2. Every attack has a readable **timing window**. Anticipation and contact frames must be clear enough to react to.
3. Dynamic light and shadow over hand-pixelled sprites, with time-of-day as a global relight.
4. Light is also used as a rim or outline for readability.
5. A rounded SNES-RPG proportion style, with "something inherently cute" [primary] (https://lrmonline.com/news/how-the-retro-inspired-sea-of-star-captures-the-feeling-of-90s-rpgs-exclusive-interview/).

---

# Synthesis

## 1. Comparison table

"n/f" means not found in a trustworthy source. Cells marked "obs." are observations from the games, not sourced facts.

| Game | Native res. | Char height | Colours / palette | Outline | Lighting | Animation pipeline | Frame counts |
|---|---|---|---|---|---|---|---|
| SOTN (1997) | 256×240 or 256×224 (sources conflict) | n/f | PS1 CLUT, 16 or 256 per texture (depth n/f); palette swaps in VRAM | obs.: dark, mostly coloured | Painted | Hand-drawn (in-house) | n/f |
| Blasphemous 1/2 | 640×360 (community) | n/f | Limited, per environment; baroque painters as reference | obs.: selective, coloured | Painted, plus light FX | Pose and palette first, then pencil roughs, then frame-by-frame pixel; no bones, no roto | n/f |
| Dead Cells | n/f | **≈50 px** (primary) | Saturated midtones; gradient maps for biomes | Toon render, no AA | **Dynamic, hand-painted normal maps** | **3D rig rendered small with no AA**, then fix-ups; easing only next to keys | n/f (prototype 30 fps) |
| Katana ZERO | n/f (640×360 unconfirmed) | n/f | n/f | obs.: none or dark | **Global neon lighting** pass unifying many artists | Hand-drawn (GameMaker 2) | n/f |
| FFT (1997) | 256×240 | n/f | **16-colour rows**, 8 unit palettes (community) | obs.: dark coloured | Painted | Hand-drawn, 2 facings mirrored (obs.) | n/f |
| Kingdom series | n/f | n/f | Chunky clusters | obs.: none | **Real-time lights and reflections** | Hand-drawn, **deliberately few frames** | "intentionally low" |
| Sea of Stars | n/f | n/f | n/f | Light used as outline | **Dynamic, custom pipeline, day/night** | Hand-pixelled; idle turnaround first | n/f (big set pieces took over a month each) |

## 2. Fundamentals common to all

**Art**
1. **One pixel size everywhere.** No runtime rotation or scaling of pixel art, and no mixels. Kingdom names rotation aliasing and non-integer scaling as the enemies. Blasphemous is "purist". FFT rotates the map, never the sprite. Output at integer multiples of the native resolution (640×360 becomes 1080p at ×3).
2. **Lock the model in one standing or idle pose,** with palette and proportions, before animating (Blasphemous, Sea of Stars).
3. **Limited, deliberate palettes.** 16-colour rows (FFT, community figure); a precise palette per environment (Game Kitchen). Variants come from palette rows or gradient maps (FFT, Dead Cells, SOTN), not from repainting.
4. **The character must out-contrast the background.** Threats get the highest saturation, contrast and brightness (Dead Cells). Silhouettes must read because "fine details can easily be lost" (Game Kitchen).
5. **Consistency beats detail.** "consistently rough" art glued together by lighting (Kingdom). A global lighting pass hid mismatched assets (Katana ZERO).
6. **Chunky clusters** (Kingdom), saturated midtones (Dead Cells), hand-made normals rather than automatic emboss (Dead Cells).

**Animation**
1. **Strong key poses first; in-betweens only near the keys** (Dead Cells). Rough animation comes before pixel polish (Blasphemous).
2. **New frames are edits of the previous frame** (Blasphemous time-lapses). This keeps clusters stable and avoids "boil".
3. **Impact comes from VFX,** not the body (Dead Cells, Katana ZERO). Effects are their own animated layer.
4. **Attacks need readable timing windows** for gameplay (Sea of Stars): clear anticipation, then contact, then recovery.
5. **Few frames are fine when the lighting and FX are rich** (Kingdom). Flicker and pixel boil are the main failure of automated pipelines (Dead Cells).
6. **Secondary motion** (scarves, capes) is a design goal (Ragebound; SOTN observed).

No source gives frame counts or millisecond timings for any of these games. For numbers, use the tutorial sources in §4 and tune by eye.

## 3. For Doug

Doug already has region grids, ramps, style passes, `turn` with `smear=`, keyframes with `tween` and `ease`, `follow`, bones and IK, the 3D front end in "Next", and lints `banding boil colours doubles flat gaps jaggies orphans pillow pop speckle specks still stipple tones wrap` (read from `src/sprite/lint.rs` and `docs/roadmap.md`, without editing anything).

### Engine features, ranked

1. **Palette rows and gradient-map recolouring.** A character renders against N named palette rows, each 16 colours or fewer, plus a "biome" gradient map for scenery. This is the FFT and Dead Cells approach, it is cheap, and it gives variants for free. It also covers the roadmap's hue-shift ramp generator.
2. **Normal-map output per frame,** derived from the region grid and its ramps, with an optional hand-painted override region ("normal hint"). Plus a `light` preview pass (direction, colour, rim). This enables the Dead Cells, Sea of Stars and Kingdom lighting styles and Katana ZERO's unifying neon. Engines consume the normals; Doug only exports them.
3. **A VFX layer on clips:** separate items for slash arcs, impact flashes, blood and dust, with their own timing and palette. The body stays cheap; the effect sells the hit (Dead Cells, Katana ZERO, Blasphemous).
4. **Timing primitives:**
   - `hold=` on key frames.
   - `hitstop=` (freeze N ms at contact).
   - "ease only next to keys" as the default tween shape (Dead Cells): tween frames cluster at the keys, not evenly.
   - `afterimage` (translucent copies of earlier frames, SOTN-style) as an alternative to `smear`.
5. **Edit-from-previous keyframes:** a key inherits the last frame's pixels and changes only named regions. This makes the Blasphemous "edit existing frames" method explicit and kills boil.
6. **3D front end** (already in Next). Dead Cells proves it at about 50 px. Copy its two lessons: render at final size with no anti-aliasing, and expect flicker, so run `boil` and `pop` on every rendered clip and allow per-frame pixel overrides.
7. **Reflection and lighting preview** (water mirror with ripple; day/night relight). This is a preview only, to check that sprites survive Kingdom- and Sea of Stars-style scenes.

### Lint checks, ranked

New lints are marked "new"; the others extend existing ones.

1. **`palette-budget`** (new): unique colours per sprite at or under a budget (default 16, the FFT figure). Each palette row must keep the same index layout.
2. **`contrast-vs-bg`** (new): the sprite's mean luminance and saturation contrast against a reference background must exceed a threshold. The silhouette must read when flattened to one colour (Dead Cells, Game Kitchen).
3. **`anticipation`** (new, clip lint): in clips tagged `attack`, the frame before the fastest motion frame must move the weapon or body opposite to the strike, and the contact frame must be held for at least X ms. X is Doug's own target; no source gives a number.
4. **`smear-needed`** (new): if a part moves more than N px between consecutive frames with no smear, afterimage or VFX, warn. Tune N by eye.
5. **`mixel`** (new, or an extension of `jaggies`): every rendered pixel must lie on the base grid. Flag rotated items that were nearest-sampled at non-90° angles without cleanEdge (Kingdom's rotation aliasing).
6. **`boil` and `pop`** (existing): treat as must-pass for 3D-front-end and bone-driven clips. This is the Dead Cells flicker problem.
7. **`secondary-lag`** (new): parts tagged cloth or hair must lag their parent by at least one frame when the parent changes direction.
8. **`hue-shift`** (extension of `tones` or `banding`): each ramp's hue must rotate monotonically from shadow to light, and highlights must not just be lightened base colours. This comes from tutorials (§4), not from the games' sources.

### Reference test subjects

Make these as **original** characters only. No game characters, names or designs. Heights are Doug's targets, chosen to suit each tier; they are not measured from the games.

1. **Gothic tier (SOTN):** a 48-px vampire-hunter scholar in a long split coat with a rapier. Clips: idle (cloth breathing), walk, a dash with 3 afterimages, and a rapier thrust with anticipation and a held contact frame. Coat on `follow`. Two palette rows: day and cursed.
2. **Baroque tier (Blasphemous):** a 64-px bell-warden friar who swings a great bronze bell on a chain. Desaturated baroque ramps: warm ochre highlights, violet shadows, coloured outlines. A heavy two-handed overhead swing of about 20 frames with long anticipation, a hit-stop, and a separate dust and spark VFX layer. Plus a kneeling idle. Build it by editing frames from previous ones. (Our own design: no capirote, thorns, censer or anything else drawn from that game's characters.)
3. **3D-rig tier (Dead Cells):** a 50-px hooded alchemist-rogue with twin daggers, made with the 3D front end, with a normal map per frame. A fast three-hit combo that is almost all key poses with easing next to the keys, a saturated enemy palette, and `boil` passing.
4. **Neon tier (Katana ZERO):** a 36-px courier with an electric baton. A dash, a one-frame slash arc VFX, a roll, and slow-motion readability (play at 0.25×). Test a global neon rim-light pass making two differently styled sprites look like one set.
5. **Tactics tier (FFT):** a 32-px chibi isometric "lantern-warden" job unit. Two facings mirrored to four, a 16-colour palette row with 4 team rows that must stay legible, a walk, a cast and a hit.
6. **Kingdom tier:** a 24-px rider on an original mount (a stag), with a 2–3 frame idle and a 6-frame gallop. Test the reflection preview and day/dusk/night relighting. Chunky clusters with `speckle` and `specks` at zero.
7. **SNES-RPG tier (Sea of Stars):** a 40-px round-proportioned monk with a quarterstaff. An idle turnaround first (front, side, back), then a combat idle, a hurt frame and an attack whose contact frame is a gameplay-readable timing cue. Relight it under a dynamic light at day and at night.

## 4. Best tutorials and resources

- **Pedro Medeiros (saint11) pixel art tutorials:** GIF tutorials covering Walk, RunCycle, AttackSheet, Swords, Impact, MotionBlur, Squash, Easings, Fabric, Outlines, Shading, Subpixel, IlluminationTechniques, and more. https://saint11.art/blog/pixel-art-tutorials/
- **Thomas Vasseur, Dead Cells 3D pipeline:** https://www.gamedeveloper.com/production/art-design-deep-dive-using-a-3d-pipeline-for-2d-animation-in-i-dead-cells-i-
- **Massé and Vasseur, Dead Cells colours:** gradient maps, saturated midtones, hand-made normals. https://www.gamedeveloper.com/production/art-design-deep-dive-giving-back-colors-to-cryptic-worlds-in-i-dead-cells-i-
- **Dan Moran's normal-mapped pixel pipeline,** with code (Broxxar/PixelArtPipeline): https://80.lv/articles/case-study-dead-cells-character-art-pipeline
- **Blasphemous animation time-lapses (Raúl Vivar):** https://www.gameanim.com/2021/02/19/blasphemous-pixel-art-animation-time-lapses/
- **Blasphemous II dev diary #7, "Bringing the Pixel to Life"** (video): https://gonintendo.com/contents/28532-blasphemous-ii-dev-diary-7-bringing-the-pixel-to-life
- **Unity, "2D Lighting for Pixel Art"** (dynamic light on pixel sprites): https://learn.unity.com/course/2d-lighting-for-pixel-art
- **Lospec:** palette list and tutorial index (not fetched in this session). https://lospec.com/palette-list and https://lospec.com/pixel-art-tutorials
- **Slynyrd Pixelblog:** hue-shifted palette building and animation (not fetched in this session). https://www.slynyrd.com/blog
- **Retronator:** analysis of Kingdom's art. https://www.retronator.com/post/670178501621678080/kingdom-norse-lands

## Gaps and what would close them

- **Frame counts, sprite heights and native resolutions** are missing for six of the seven games. The reliable way to get them is to measure legally owned game captures at native resolution (count frames at 60 fps, measure sprite bounds). That is analysis for internal targets, not copying.
- Two primary sources could not be read directly: the Blasphemous II dev diary #7 video and the Blasphemous Kickstarter "How characters are created" post (blocked with HTTP 403, so it was read via search text). They are the best leads for Blasphemous specifics.
- The TCRF Katana ZERO page served text addressed to AI agents instead of content. It was ignored, and nothing from it is used here.
