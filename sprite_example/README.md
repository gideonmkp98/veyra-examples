# Clover Crossing - sprite_example

Een speelbare sprite-testgame met de bestaande Veyra Engine en de meegeleverde
Clover Valley 16x16 Farming RPG-sprites van Josee. Verken een dorp met huizen,
akkers, een boomgaard, dierenweide, bos en vijver. Verzamel zes wilde kruiden
en lever ze af bij de kist op het dorpsplein.

## Starten

Vanuit de workspace:

```powershell
cargo run -p sprite_example
cargo run --release -p sprite_example -- --fps 144
```

- F11 wisselt tussen venstermodus en randloos volledig scherm.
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
  FPS-weergave, vloeiende camera, altijd rennen en minimap gelden per speelsessie.
  De simulatie staat stil zolang het menu open is.

Idle-, loop- en renanimaties reageren op de bewegingsrichting. Links gebruikt
horizontaal gespiegelde zijframes. Bomen en huizen worden op basis van hun
voetpositie gesorteerd: je loopt achter hun bovenkant langs. Water, stammen,
hekwerk en de onderkant van gebouwen blokkeren beweging. De dieren en slimes
zijn geanimeerde decoratie. Gewassen zijn decoratie; deze demo draait om
verkennen en sprites, niet om een volledige farming-simulatie. Geen savegames.

## Performance

Kies **Performance** in het hoofdmenu. Gebruik voor een meting zonder de
standaardlimiet van 60 FPS een releasebuild.

```powershell
cargo run --release -p sprite_example -- --fps unlimited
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
Vergelijk bij dezelfde venstergrootte en dezelfde FPS-limiet. De meting omvat
de CPU-renderer van de game, Veyra en eventuele wachttijd door de FPS-limiet.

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
werkt ook. Voor een gekopieerde executable of een alternatieve assetmap:

```powershell
.\target\release\sprite_example.exe --assets "C:\pad\naar\sprites" --fps 144
```

De verwachte submappen en bestandsnamen staan centraal in `src/catalog.rs`.
De meegeleverde map heet bewust `Enviroment`, zoals in het originele pack.
Ontbrekende bestanden, ongeldige PNG's en atlasgebieden geven bij opstarten
een fout met context; de game draait niet door met ontbrekende beelden.
De sprites worden niet aangepast of opnieuw gegenereerd. Alleen dit voorbeeld
heeft de extra `png` dependency; `veyra` blijft ongewijzigd.

## Structuur

```text
src/
  graphics/
    assets.rs     PNG-decoder, TextureId, AssetStore-cache, Sprite, Atlas
    animation.rs  Clip: frames + FPS, onafhankelijk van de gameloop
    renderer.rs   CPU-blitter, alpha, clipping, flip, dieptesortering, schaling
  performance.rs  Afzonderlijke scène voor de spritetest
  catalog.rs      Clover Valley-specifieke bestanden, regions, pivots, clips
  world.rs        Tilemap, mapopbouw, decoratie, obstakels, verzamelplekken
  camera.rs       Begrensde volgcamera in wereldcoordinaten
  game.rs         Speltoestand, input, interacties, renderqueue en HUD
  ui.rs           Klein bitmaplettertype voor de interface
  lib.rs          Modules beschikbaar voor integratietests
  main.rs         CLI, assetpad, laden en run_game
```

### Laad- en renderpad

1. `AssetStore::load` decodeert een bestand eenmalig. Canonieke paden worden
   gecachet: hetzelfde bestand geeft hetzelfde `TextureId` terug.
2. Textures bevatten RGBA-pixels. `Atlas` beschrijft een regelmatig raster;
   `Sprite` verwijst naar een gecontroleerde region en een pivot. Een texture
   wordt gedeeld door alle frames, niet gekopieerd per sprite.
3. `Catalog` koppelt die generieke types aan dit specifieke pack. Tegels zijn
   16x16; karakter- en dierframes zijn 64x64 met transparante marges. De pivot
   ligt bij de voeten, niet bij de linkerbovenhoek van het zichtbare figuur.
4. `Clip::sample(seconds)` kiest het animatieframe op basis van verstreken
   tijd. Het framenummer hangt niet af van hoeveel keer er getekend wordt.
5. De terreinlaag wordt eenmaal opgebouwd. Per frame wordt alleen het zichtbare
   cameragebied gekopieerd. Objecten en personages gaan door een hergebruikte
   renderqueue, gesorteerd op voetpositie.
6. De blitter tekent rechtstreeks in Veyra's bestaande `Canvas.pixels`, met
   clipping en correcte alpha-compositie. De camera toont minimaal 480x320 pixels en benut extra
   schermruimte voor meer kaart. De renderer schaalt met nearest-neighbor.

Dit is nog een CPU-renderer. Paden en water gebruiken negen randtegels op
basis van directe buren; het is geen volledige 47-tile autotiler. De brug en
akkergrond zijn eenvoudige canvasvormen naast de bestaande sprites.

### Een sprite toevoegen

Laad het bestand in de catalogus, maak een Atlas of een losse region, en geef
het Sprite-handle aan een object. Bijvoorbeeld:

```rust,ignore
let texture = store.load("Tilesets/Grass_free.png")?;
let atlas = Atlas::new(&store, texture, (16, 16), (0, 0))?;
let grass = atlas.sprite(&store, 0, 0)?;
```

Gebruik voor een personage een pivot bij de voeten, bijvoorbeeld `(32, 40)`
voor het huidige 64x64-boy-frame. Bouw een `Clip` met de gewenste framevolgorde
en FPS. TextureId-handles horen bij hun oorspronkelijke AssetStore; bewaar
de store zolang sprites ermee getekend worden.

### Later naar de engine

`graphics/assets.rs` en `graphics/animation.rs` hebben geen afhankelijkheid van
Veyra of spelregels. Deze zijn de eerste kandidaten om over te nemen.
`graphics/renderer.rs` vormt de adapter naar Canvas; een toekomstige GPU-backend
kan dezelfde sprite-/atlasbeschrijvingen gebruiken, maar zal textures uploaden
en draw calls bundelen. De camera is ook generiek bruikbaar.

Houd `catalog.rs`, de map, de opdracht en de HUD in de game: daarin zitten de
specifieke assetcoordinaten en spelregels. De modules zijn een werkend voorstel
in het voorbeeld, geen nieuwe engine-API. Er is nog geen hot reload,
asynchroon laden, texture-unloading of GPU-resourcebeheer.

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
