# Bospost

Breng acht pakjes naar vier adressen in zestig seconden. Elk adres komt twee keer aan de beurt. Loop naar het pakje bij de rode brievenbus midden op het plein. Zodra je het draagt, verschijnt een envelop bij het juiste adres. Loop de gele markering in en keer terug voor het volgende pakje.

Een botsing met slijm kost drie seconden. Tijdens een sprint kun je veilig door een slijmmonster heen. Na de vierde bezorging komt er een derde bij. Probeer zoveel mogelijk tijd over te houden. Je beste tijd blijft bewaard tot je het spel sluit.

## Spelen

Start op Windows [Bospost.exe](Bospost.exe) of voer vanuit de workspace op Windows of macOS het volgende uit.

```sh
cargo run --release -p bospost
```

| Toets | Actie |
| --- | --- |
| Enter | Beginnen of na afloop een nieuwe ronde spelen |
| WASD of pijltjes | Lopen |
| Spatie | Korte sprint in de looprichting |
| P | Pauze en hervatten |
| F11 | Volledig scherm |
| Escape | Afsluiten |

![Bospost tijdens een bezorging](bospost.png)

## Spriteproject in LocalArt

Alle spritebeelden komen uit het LocalArt-project **Bospost** (`ws-167967353f51`). Het [originele ZIP-bestand](Bospost-spritepack.zip) is door `export_sprite_project` gemaakt. De game laadt de PNG-atlassen via `AssetStore::load_atlas_bytes`. De bestanden zijn ingebouwd in de executable. Je hebt tijdens het spelen geen Python, ComfyUI of MCP nodig.

| Map | MCP-tool | Inhoud |
| --- | --- | --- |
| [bode](assets/bode/) | make_actor | 8 richtingen, stilstaan, lopen en sprinten, 160 frames |
| [pad](assets/pad/) | make_paths | 16 padtegels met verbindingsmaskers. De vrije grasranden vullen het terrein |
| [dorp](assets/dorp/) | generate_pack | Torenhuis, molen, huis en bakker |
| [boshut](assets/boshut/) | refine_variant en save_sprite | Het huis met alleen de grootste vorm en een donkere contour |
| [bos](assets/bos/) | generate_pack | Bomen, struiken en rots |
| [post](assets/post/) | generate_pack | Pakket, slijm, bloemen, bord en brief |
| [plein](assets/plein/) | generate_pack | Brievenbus, haag, paddenstoelen en krat |

Per map bevat `recipe.json` de instellingen van de generator. De koerier en paden zijn procedureel gemaakt. De objectensets gebruiken lokale AI en de Clean-verwerking. De set bevat ook ongebruikte varianten. Zo gebruikt het spel de losse boshut en de rode brievenbus uit Plein. Veyra tekent de tekst, panelen, schaduwen en doelmarkering met zijn ingebouwde tekenfuncties.

De wereld staat in [village.rs](src/village.rs), de spelregels in [round.rs](src/round.rs) en de bediening en HUD in [main.rs](src/main.rs). Vervang bij eigen exports de relevante atlas met behoud van raster en clipvolgorde en bouw het spel opnieuw.

## Controleren

```sh
cargo test -p bospost
```

De routetest speelt tien rondes met gewone bewegingsinvoer en dezelfde botsingsregels als de game. Voor een nieuw spelbeeld kun je in PowerShell het volgende uitvoeren.

```powershell
$env:BOSPOST_PREVIEW = "1"
cargo test -p bospost preview
```
