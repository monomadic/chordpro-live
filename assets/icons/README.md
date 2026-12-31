# macOS app icon

**Confetti Gradient** is the app icon. Its background follows the blue
and pink glitter in the pick. The built-in image generator adapted
[Confetti on black](wild/confetti.png) for this version. Earlier defaults
remain available as [Vermilion](vermilion.icns) and [the rainbow LIVE pick](icon-01.icns).

`packaging/build-app.sh` copies `confetti-gradient.icns` to
`ChordProLive.app/Contents/Resources/AppIcon.icns`. To change the app icon,
point `ICON` in that script at another `.icns` here.

Run `assets/icons/build-icon.sh` on macOS to regenerate the ICNS from
`confetti-gradient.png`. Pass a file stem such as `vermilion` to rebuild
an alternative. Keep the 1024 × 1024 master opaque and full bleed so macOS
26 can apply its own corners. Transparent padding produced an extra light
tile at some sizes. Use `iconutil` for the ten standard and Retina images.
The older PNG-only exporter passed its own checks but produced garbled
16 and 32 px images when drawn through NSWorkspace.

The built-in image generator made the Vermilion pick
(`exec-69731f2a-ea09-428f-a326-58cd18dabafa.png`). The master uses a
1196 px square crop at (16, 46) with a graphite backing in the corners.

## C and strings alternatives

Each design has a PNG and a matching macOS ICNS. Finishes, Wild and
Encore keep their original 1254 × 1254 artwork. The ICNS files use
1024 × 1024 images and the same native export as Vermilion. The preview
sheets show the icons rendered by macOS.

**[Finishes](finishes/)** includes Ivory, Tortoise, Cobalt and Blackguard.
The first icon on the sheet is Vermilion for comparison.

![Vermilion and four alternative finishes](finishes/preview.png)

**[Wild](wild/)** brings the earlier split-pick colours and materials to
the C and strings design. The two neon green options are
[Acid](wild/acid.icns) and [Limewire](wild/limewire.icns).

![Acid, Limewire, Afterglow, Sour Pop, Meltdown, Hologram, Arcade, Confetti and Supernova](wild/preview.png)

**[Encore](encore/)** pairs each pick with its own background, from
Fuzz’s purple checkerboard to Poolside’s sunlit water.

![Fuzz, Poolside, Hot Rod, Disco, Pop Art and Morpho](encore/preview.png)

**[Neon](neon/)** uses flat colour on black in the top row and pairs
neon colours in the bottom row. Each design includes an editable SVG.
To render a 1024 × 1024 PNG from the repository root, run
`rsvg-convert assets/icons/neon/voltage.svg -o assets/icons/neon/voltage.png`.

![Voltage, Pulse, Mixtape, Ultraviolet, Heatwave and Riptide](neon/preview.png)

## Split-pick alternatives

- `split-pick.icns`: original blue/red split-pick concept (number 2 from the
  first coloured concept board).
- `split-pick-enamel.icns`: photorealistic clear-enamel treatment.
- `split-pick-translucent.icns`: retro marbled blue/red translucent pick
  (number 4 from the retro concept board).
- Matching `.png` files are 1024×1024 RGBA masters, with transparent space
  outside the rounded ivory tile. Presentation backgrounds and labels are removed.

All alternatives include 16, 32, 64, 128, 256, 512 and 1024 pixel representations.
The original concept was extracted from a roughly 380-pixel tile and upscaled;
its 1024-pixel representation does not contain additional source detail.
The enamel source tile was roughly 1016 pixels wide. These exports preserve
raster concept artwork; they are not vector redraws. Neither is installed as
an application default.


Artwork was generated using the built-in image generation tool in the icon
exploration chat. Original concept source: `exec-4fdf053a-2fc1-4c4e-867c-7111233f8275.png`;
enamel source: `exec-2eed244b-735a-4409-bf59-98eaeb1d31db.png`.
Export: crop the selected tile, mask its rounded corners, center it at 824 pixels
wide on a transparent 1024-pixel canvas, and resize with Lanczos filtering.
The ICNS containers store PNG chunks resized with Pillow; all representations decoded
successfully. Apple's `iconutil` rejected the intermediate iconsets on this host.

To regenerate and validate the split-pick alternatives from their masters, run
`python3 assets/icons/build.py` with Pillow installed. The exporter includes
standard and Retina PNG representations in the ICNS container.

The translucent alternative was extracted from the roughly 413-pixel tile in
`exec-048763fb-531e-4ddc-a7aa-2e4cb44a861d.png`, cropped at
(85, 511)–(498, 919), with an 88-pixel rounded-corner mask. It uses the same
824-pixel tile width on a transparent 1024-pixel canvas. Large sizes are
upscaled from the concept board; this export adds no new source detail.

## Electric alternatives

- `split-pick-illuminated-resin.icns`: neon board number 2, lit blue/red resin.
- `split-pick-after-hours.icns`: neon board number 4, glowing CP on black.

Both have matching transparent 1024-pixel PNG masters and standard/Retina
representations, validated by `build.py`. Source board:
`exec-edecc3dd-d1b7-4ea9-80ad-10ec85a61e4c.png`. Tile crops are
(657, 22)–(1189, 533) and (657, 615)–(1189, 1143), respectively, with
112-pixel rounded-corner masks. As with the other board exports, these are
upscaled raster concepts, centered at 824 pixels wide on a 1024-pixel canvas.

## Neon colourways on black

The original marbled resin style with vivid pigments on black tiles:

1. `split-pick-neon-pink-blue.icns`
2. `split-pick-neon-cyan-violet.icns`
3. `split-pick-neon-blue-magenta.icns`
4. `split-pick-neon-lime-pink.icns`

Each has a matching RGBA PNG master and all standard/Retina representations.
These are colour variations, not neon-tube designs. They do not change the
app's default icon. Source board: `exec-1f8c9f28-85e5-45a9-bbda-714af9f56d0c.png`.
Crops (left, top, right, bottom), in order: (93, 37, 598, 534),
(655, 37, 1160, 534), (93, 626, 598, 1126), (655, 626, 1160, 1126).
Each uses a 110-pixel rounded-corner mask, resized with Lanczos filtering to
824 pixels wide and centered on a transparent 1024-pixel canvas. Large sizes
are upscaled from the roughly 505-pixel source tiles.

## Playful material alternatives

1. `split-pick-holographic-backstage.icns`
2. `split-pick-forbidden-gummy.icns`
3. `split-pick-arcade-boss.icns`
4. `split-pick-glitter-bomb.icns`
5. `split-pick-liquid-psychedelia.icns`
6. `split-pick-pocket-universe.icns`

Each has a matching 1024-pixel RGBA PNG master and standard/Retina sizes.
Source board: `exec-312140c5-f35b-4ca1-8db9-60e8e65c90a1.png`.
Tile crops (left, top, right, bottom), in order:
- holographic-backstage: (75, 29, 492, 440)
- forbidden-gummy: (562, 29, 979, 440)
- arcade-boss: (1047, 29, 1464, 440)
- glitter-bomb: (75, 511, 492, 931)
- liquid-psychedelia: (562, 511, 979, 931)
- pocket-universe: (1047, 511, 1479, 931)

Exports use a 90-pixel corner mask, Lanczos resizing to 824 pixels wide, and
transparent 1024-pixel canvases. The cosmic version includes extra space
and a mask extension for its orbital ring. Large sizes are upscaled from
roughly 417-pixel source tiles. These alternatives do not change the app default.

## LIVE lettering alternatives

1. `split-pick-backstage-pass.icns`
2. `split-pick-candy-live.icns`
3. `split-pick-arcade-live.icns`
4. `split-pick-glitter-encore.icns`
5. `split-pick-psychedelic-live.icns`
6. `split-pick-cosmic-live.icns`

Each includes a matching 1024-pixel RGBA PNG master and standard/Retina sizes.
Source board: `exec-e30000af-b957-4f43-84ca-ed65b0246b2e.png`.
Crops (left, top, right, bottom), in order:

- backstage-pass: (62, 21, 490, 440)
- candy-live: (553, 21, 981, 440)
- arcade-live: (1044, 21, 1472, 440)
- glitter-encore: (62, 503, 490, 930)
- psychedelic-live: (553, 503, 981, 930)
- cosmic-live: (1044, 503, 1472, 930)

Exports use 92-pixel corner masks and Lanczos resizing to 824 pixels wide,
centered on transparent 1024-pixel canvases. Large sizes are upscaled from
roughly 428-pixel source tiles. These do not change the default app icon.

## Gold embossed LIVE alternatives

1. `split-pick-holographic-gold.icns`
2. `split-pick-candy-gold.icns`
3. `split-pick-arcade-gold.icns`
4. `split-pick-glitter-gold.icns`
5. `split-pick-psychedelic-gold.icns`
6. `split-pick-cosmic-gold.icns`

Each includes a matching 1024-pixel RGBA PNG master and standard/Retina sizes.
Source board: `exec-905fe5e4-4dd5-4906-add8-e142b1c5083c.png`.
Crops (left, top, right, bottom), in order:

- holographic-gold: (62, 21, 490, 440)
- candy-gold: (553, 21, 981, 440)
- arcade-gold: (1044, 21, 1472, 440)
- glitter-gold: (62, 503, 490, 930)
- psychedelic-gold: (553, 503, 981, 930)
- cosmic-gold: (1044, 503, 1472, 930)

Exports use 92-pixel corner masks and Lanczos resizing to 824 pixels wide,
centered on transparent 1024-pixel canvases. Large sizes are upscaled from
roughly 428-pixel source tiles. These do not change the default app icon.
