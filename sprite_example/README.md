# Clover Crossing - sprite_example

Een speelbare sprite-testgame met de bestaande Veyra Engine en de meegeleverde
Clover Valley 16x16 Farming RPG-sprites van Josee. Verken een dorp met huizen,
akkers, een boomgaard, dierenweide, bos en vijver. Verzamel zes wilde kruiden
en lever ze af bij de kist op het dorpsplein.

## Nieuwe enginefuncties in fase 3

- Open met **O** de instellingen. **Menu Language** wisselt tussen Engels en Nederlands voor het hoofdmenu, de instellingen, de besturing, het pauzemenu en de spelhints. De Nederlandse teksten staan in `src/game/nl.json` en worden ingebouwd in de game. Overige schermen blijven Engelstalig.
- **Menu Size** vergroot de instellingen en het pauzemenu naar 115%. Het profiel onthoudt beide keuzes, ook na het laden van een ander spel.
- Tussen 17.00 en 20.00 uur wordt het donker. De speler en de dorpskist geven licht en obstakels werpen schaduwen. Tussen 04.00 en 07.00 uur wordt het weer licht.
- Kruiden, kristallen en vissen geven een korte uitbarsting van deeltjes. De effecten pauzeren met de spelwereld. De Performance-test slaat belichting en deeltjes over.

Controllerondersteuning staat standaard aan, ook bij `cargo run --release -p sprite_example`. Gebruik A om te starten, de linkerstick om te lopen, de rechtertrigger om te rennen en het richtingskruis om te lopen of menuopties te kiezen. De linkerstick navigeert niet door menu's. Met `--no-default-features` kun je zonder controllerbackend bouwen.

Bij verbindingsproblemen kun je vanuit de workspace `cargo run -p veyra --example gamepad_probe --features gamepad` uitvoeren. Klik op het testvenster en druk binnen 15 seconden op knoppen of beweeg de sticks. De terminal toont de invoer; A maakt het venster groen. Deze test gebruikt dezelfde invoerlaag als de game: Apple's GameController-framework op macOS en gilrs op andere platformen. `--example gamepad_hid_probe` test ter vergelijking de gilrs-laag rechtstreeks.

| Knop | Actie |
| --- | --- |
| Onder / A | Bevestigen of gebruiken |
| Rechts / B | Terug of hoofdmenu |
| Links / X | Kristal delven |
| Boven / Y | Tas |
| Linker- en rechterschouderknop | Kaart en routehulp |
| Start / Select | Pauze en instellingen |

## Spelprofiel en tijd

- **F3** opent je profiel. Vul je spelernaam en boerderijnaam in. Tab wisselt van veld, Apply past de namen toe en F3 annuleert. De namen worden met de spelvoortgang opgeslagen. Oudere saves gebruiken Robin en Clover Farm.
- **F10** opent Dear ImGui als je start met `cargo run --release -p sprite_example --features imgui`. Gebruik de tabs voor de scène, objecten, assets, animatie, camera, profiler en console. Typ `help` in de console. Wijzigingen aan de speler kunnen in een save terechtkomen.
- **F6** wisselt tussen profiler, botsingsvlakken, sprites, speleranimatie en uit. **F7/F8** bladeren door de tekenlijst of de animatieframes. **F9** volgt opnieuw de live animatie of keert terug naar de eerste sprite.
- **F5** opent drie handmatige opslagvakken en een apart automatisch vak. Klik bij een bezet vak nogmaals op Overwrite om te vervangen. Load herstelt direct de gekozen save. Bewaar dus eerst je voortgang. De game slaat na 60 actieve spelseconden, bij terugkeer naar de titel en bij normaal afsluiten vanuit het spel automatisch op.
- **F2** opent hoofdvolume, muziek, effecten, volledig scherm, vensterformaat en toetsen. Kies een actie en druk een vrije letter in. Pijltjes, spatie en de linkermuisknop blijven als alternatief werken. De gekozen venstergrootte geldt na herstart.
- **O** beheert FPS, camera, automatisch rennen en minimap. **F11** wisselt volledig scherm. Wijzigingen worden bewaard. Sluit de F2- en F5-panelen met Backspace of dezelfde functietoets.
- **Min en =** wisselen tussen 0,5x, 1x, 2x en 4x voor gewasgroei en de dagcyclus. De dag begint bij een nieuw spel om 08.00 uur en duurt op normale snelheid vier minuten. Beweging en vissen behouden hun tempo. Menu's en pauze zetten de simulatie stil.

De game bewaart de locatie, dag en minuut, snelheid, verzamelde kruiden, afleverstatus, routehulp, kristallen, vissen en boerderij inclusief inventaris en gewassen. Een lopende worp of zwaai wordt bij laden afgebroken. Profielen staan onder `%LOCALAPPDATA%/Veyra/CloverCrossing` op Windows en `~/Library/Application Support/Veyra/CloverCrossing` op macOS. Gebruik `--profile PAD` voor een aparte testmap.

## Geluid

De game speelt een eigen muzieklus en korte effecten voor kruiden, kristallen en gevangen vissen. Zonder beschikbaar audioapparaat blijft de game stil speelbaar. Snapshots openen geen audioapparaat.

## Starten

Vanuit de workspace:

```powershell
cargo run -p sprite_example
cargo run --release -p sprite_example -- --fps 144
```

- F11 wisselt tussen venstermodus en randloos volledig scherm.
- Klik op een optie in het hoofdmenu of op een instelling om deze te wijzigen.
- Kies in het hoofdmenu met W/S of de pijltjes en bevestig met Enter of Spatie.
  Tab gaat terug of opent het hoofdmenu. Resume hervat je huidige spel.
- WASD / pijltjes: lopen; Shift: rennen.
- E / Spatie: kruiden verzamelen of afleveren bij de kist.
- F of linkermuisknop delft een blauw kristal binnen bereik. Vind alle drie
  voor de titel Master Miner. Deze opdracht staat los van de kruiden.
- Aan de oostkant van het dorp loopt een steiger vanaf de brug naar het zuiden.
  Druk daar op E om de lijn uit te gooien. Druk binnen een seconde opnieuw
  op E zodra het gele uitroepteken bij de dobber verschijnt. Vier verschillende
  vissen leveren de titel Master Angler op.
- M: minimap (oranje = steiger, blauw = kristallen, wit = speler, lichtgeel = kruiden, paars = kist).
- H: uitleg; P: pauze; Escape: afsluiten.
- Q schakelt het vuurvliegjespad in of uit. Volg het langs obstakels naar
  het volgende kruid en na de zesde vondst naar de kist. Gebruik E bij je doel.
- O opent en sluit de instellingen. Kies met omhoog/omlaag en wissel met Enter.
  Bij **FPS LIMIT** kies je met links en rechts uit 30, 60, 90, 120, 144, 165,
  240 FPS en UNLIMITED. Enter of een muisklik kiest de volgende waarde.
  De beginwaarde komt uit het profiel (standaard 60). Met `--fps` kies je een andere startwaarde.
  De simulatie staat stil zolang het menu open is.

Idle-, loop- en renanimaties reageren op de bewegingsrichting. Links gebruikt
horizontaal gespiegelde zijframes. Bomen en huizen worden op basis van hun
voetpositie gesorteerd: je loopt achter hun bovenkant langs. Water, stammen,
hekwerk en de onderkant van gebouwen blokkeren beweging. De dieren en slimes
zijn geanimeerde decoratie. Voortgang geldt voor de huidige speelsessie.

## Inventaris, akker en winkel

Met **I** open je de inventaris. Je begint met 12 goud en zes zakjes zaad.
Kies met 1, 2 of 3 je gewas of klik op een zakje in de inventaris. Gebruik in de winkel en inventaris het muiswiel of de pijltjestoetsen om alle acht rijen te bekijken. Alleen zaden kun je uitrusten.

| Toets | Gewas | Zaad | Groeitijd | Verkoop |
| --- | --- | ---: | ---: | ---: |
| 1 | Wortel | 2 G | 12 s | 5 G |
| 2 | Bloemkool | 4 G | 22 s | 10 G |
| 3 | Druiven | 7 G | 35 s | 18 G |

Loop vanaf de kist naar linksonder, naar **FARM**. De zuidelijke akker
heeft 21 vakken. De noordelijke akker is decoratie. Druk bij het omlijnde
vak op E om te planten en nogmaals om water te geven. E�n keer water geven
is genoeg. Blauw betekent droog, goud betekent oogstrijp. Oogst met E.
De groei pauzeert tijdens menu’s, winkelen en de performancetest.

De kraam **SHOP** staat rechts van de kist. Ga voor de toonbank staan en
druk op E. Klik op een rij of kies met omhoog/omlaag en bevestig met Enter.
De bovenste drie rijen verkopen zaden. Via de overige rijen verkoop je ��n
gewas, vis (6 G) of kristal (12 G) per keer. Tab sluit de winkel. Kruiden
blijven bestemd voor de dorpskist. Je vangst- en mijnbouwtellers blijven
behouden na verkoop.

## Performance

Kies **Performance** in het hoofdmenu. Via `Game::frame_limit` schakelt de
game de FPS-limiet automatisch uit tijdens de test. Tab herstelt de vorige
limiet. Gebruik een releasebuild voor een representatieve meting.

```powershell
cargo run --release -p sprite_example
```

| Toets | Effect |
| --- | --- |
| Links / rechts | 100 sprites minder / meer |
| Shift + links / rechts | 1.000 minder / meer |
| Omlaag / omhoog | 1 minder / meer |
| Tab | Terug naar het menu |

De test begint met 500 sprites. Bij 0 zie je de basiskosten van achtergrond,
HUD, schaling en vensterweergave. Tot 20.000 bewegende dieren en slimes worden
per frame geanimeerd, op diepte gesorteerd en getekend. Je dorp blijft gepauzeerd.
De teller toont de werkelijk gemeten FPS en gemiddelde milliseconden per frame
over minstens een halve seconde. Na een aanpassing begint de meting opnieuw.
Vergelijk bij dezelfde venstergrootte. De meting omvat zowel de game als
de CPU-renderer en vensterpresentatie van Veyra.

## Actions

In `src/controls.rs` koppelt `bindings()` de fysieke knoppen aan een
`InputMap<Action>`. Zo activeren F en de linkermuisknop allebei `Mine`.
`read()` gebruikt `axis_vec2` voor beweging, `is_down` voor rennen en
`is_just_pressed` voor eenmalige acties. De spatiebalk bevestigt in het menu
en verzamelt in de wereld. `State::tick` verwerkt alleen de actieve context.

De game gebruikt Veyra's `Vec2` voor beweging, camera en routeafstanden,
`Rect` voor obstakels en de testinterface, `Region` voor sprites en `Color`
voor PNG-kleuren, transparantie en de interface.

## Assets vinden

De standaardmap is `sprites/` naast de Cargo.toml van dit voorbeeld. Het pad
is gebaseerd op `CARGO_MANIFEST_DIR`, dus starten vanuit een andere werkmap
werkt ook. Voor een alternatieve assetmap:

```powershell
.\target\release\sprite_example.exe --assets "C:\pad\naar\sprites" --fps 144
```

Het assetpad wordt één keer gekozen, in deze volgorde:

1. `--assets PAD`, relatief aan de werkmap van de gebruiker;
2. met de feature `portable`: `assets/sprites` naast de executable (op macOS
   `Contents/Resources/assets/sprites` in de `.app`);
3. anders: `sprites/` in de broncode.

Een portable build valt nooit terug op de broncode. Ontbreekt er een sprite,
dan stopt de game met een melding met bron, map en bestand.

## Portable build

```powershell
py -3 tools/portable.py sprite_example     # Windows
python3 tools/portable.py sprite_example   # macOS
```

Dit levert `target/portable/CloverCrossing-0.1.0-<host>.zip` op, met
`Clover Crossing/CloverCrossing.exe` (of `Clover Crossing.app`), `assets/sprites`
en een `README.txt` voor spelers. De pakketinstellingen staan onder
`[package.metadata.veyra.portable]` in `Cargo.toml`. Saves en instellingen
blijven in `%LOCALAPPDATA%\Veyra\CloverCrossing` of
`~/Library/Application Support/Veyra/CloverCrossing`, ook als je de game
verplaatst. Zie [Portable builds](../../docs/src/portable.md).

De verwachte submappen en bestandsnamen staan centraal in `src/catalog.rs`.
De meegeleverde map heet bewust `Enviroment`, zoals in het originele pack.
Ontbrekende bestanden, ongeldige PNG's en atlasgebieden geven bij opstarten
een fout met context; de game draait niet door met ontbrekende beelden.
Veyra laadt de PNG-bestanden en bewaart de textures in een `AssetStore`.
De game gebruikt de eigen `png`-dependency alleen om snapshots weg te schrijven.

## Structuur

```text
src/
  graphics/
    renderer.rs   Cameragrootte en randloze presentatie via PixelViewport
  farm.rs         Inventaris, gewasgroei en handel
  farm/view.rs    Akker, winkelkraam en inventarisschermen
  performance.rs  Afzonderlijke scene voor de spritetest
  catalog.rs      Clover Valley-specifieke bestanden, regions, pivots, clips
  world.rs        Tilemap, mapopbouw, decoratie, obstakels, verzamelplekken
  game.rs         Speltoestand, input, interacties, renderqueue en HUD
  ui.rs           Veyra-thema, titelknoppen en HUD-elementen
  game/menus.rs   Instellingen, hulp en navigatie met UiLayout
  game/session/   Schermen voor audio, toetsen, profiel en opslag
  lib.rs          Modules beschikbaar voor integratietests
  main.rs         CLI, assetpad, laden en run_game
```

### Laad- en renderpad

1. `AssetStore::load_atlas` combineert het laden van de PNG en het maken van het raster. Canonieke paden worden
   gecachet: hetzelfde bestand geeft hetzelfde `TextureId` terug.
2. Textures bevatten ARGB-pixels (0xAARRGGBB). `Atlas` beschrijft een regelmatig raster;
   `Sprite` verwijst naar een gecontroleerde region en een pivot. Een texture
   wordt gedeeld door alle frames, niet gekopieerd per sprite.
3. `Catalog` koppelt die generieke types aan dit specifieke pack. Tegels zijn
   16x16; karakter- en dierframes zijn 64x64 met transparante marges. De pivot
   ligt bij de voeten, niet bij de linkerbovenhoek van het zichtbare figuur.
4. De catalogus bewaart Veyra-animaties. De speler en kist hebben elk een eigen
   `Animator`. Lopen herhaalt zich, de pikhouweel en kist spelen eenmalig af
   met `PlaybackMode::Once`. Dieren gebruiken `Animation::sample` met een tijdsverschil.
5. `Camera2D` volgt de speler binnen de kaartgrenzen. Met `pixel_offset()`
   krijgen de vooraf opgebouwde terreinlaag en de sprites dezelfde verschuiving. Per frame wordt alleen het zichtbare
   cameragebied gekopieerd. Objecten en personages gaan door een hergebruikte
   renderqueue, gesorteerd op voetpositie.
6. `Tilemap` bouwt de lagen voor gras, paden en water eenmalig op.
   `autotile_9slice` kiest randtegels op basis van de vier directe buren.
   De vegetatie gaat via `enqueue_layer_sorted` mee in de dieptesortering
   van `Canvas::draw_sprites_sorted`. Op de vijver tekent
   `draw_layer_with_camera` alleen zichtbare reflecties. De tegels delen
   een animatie met verschillende startmomenten. Performance Mode gebruikt
   een vaste achtergrond zonder deze reflecties.
7. `Canvas::present_to` schaalt het beeld naar het venster. Wanneer de gehele
   schaalfactor randen zou overlaten, vult de game het venster zelf met
   nearest-neighbor-schaling. In beide gevallen zet `PixelViewport::window_to_canvas`
   muisklikken om naar de juiste menupositie.

De CPU-renderer tekent de brug en akkergrond met eenvoudige canvasvormen.

### Beweging, route en interactie

- `world.rs` bewaart het terrein in een `Grid<Ground>`. De minikaart leest
  hetzelfde raster. `move_and_slide_grid` test de voeten van de speler
  tegen watertegels, obstakels en de kaartgrenzen. Brug en steiger zijn
  begaanbaar.
- `navigation.rs` geeft de bereikbare startpunten rond de speler door aan
  Veyra via `find_nearest_from` (BFS) voor het Q-spoor. De game controleert
  de voetafdruk van de speler en het laatste stukje naar het exacte doel.
- `farm.rs` bewaart de 21 akkers in een `Grid<Option<Plant>>`.
  `nearest_interactable` kiest de dichtstbijzijnde `TriggerZone` voor zowel
  de aanwijzing als de actie met E.

### Een sprite toevoegen

Laad het bestand in de catalogus, maak een Atlas of een losse region, en geef
het Sprite-handle aan een object. Bijvoorbeeld:

```rust,ignore
let atlas = store.load_atlas("Tilesets/Grass_free.png", (16, 16), (0, 0))?;
let grass = atlas.sprite(&store, 0, 0)?;
```

Gebruik voor een personage een pivot bij de voeten, bijvoorbeeld `(32, 40)`
voor het huidige 64x64-boy-frame. Bouw een `Animation` met de gewenste framevolgorde
en FPS. TextureId-handles horen bij hun oorspronkelijke AssetStore; bewaar
de store zolang sprites ermee getekend worden.

### Verdeling tussen engine en game

Veyra beheert de [assets en atlassen](../../docs/src/assets.md) en verzorgt de
[spriteweergave](../../docs/src/sprites.md). De game kiest de bestanden,
de animatieframes, de camerabeweging en de spelregels. Een atlas gebruikt
alleen volledige cellen. Eventuele restpixels aan de randen vallen buiten het raster.

## Controle en previews

```powershell
cargo test -p sprite_example
cargo clippy -p sprite_example --no-deps -- -D warnings
cargo run -p sprite_example -- --snapshot target/clover-preview.png
```

`--snapshot` gebruikt hetzelfde renderpad en schrijft een 1440x960 PNG zonder
een venster te openen. De tests controleren o.a. caching, transparantie,
atlasgrenzen, animatietiming, spiegeling, camera, de opdracht en bereikbaarheid
van alle verzamelplekken via een flood-fill over de collisiemap.

## Credits

Sprites: **Clover Valley 16x16 Farming RPG Asset Pack (free)**, **Josee**.
De oorspronkelijke `sprites/READ ME.txt` is behouden.
