# Willowbrook Farm

Een speelbare, isometrische farming-demo met Veyra's Game- en Input-API.
Plant en verkoop acht gewassen om een eenmalige bonus van 100 goud te verdienen.
Daarna kun je blijven boeren. Zaden en water zijn onbeperkt.

Vanuit de workspace:

```powershell
cargo run -p farming_test_game
```

## Besturing

- Enter: introductie sluiten; H opent/sluit de hulp.
- WASD of pijltjes: bewegen in de richting op het scherm.
- 1 / 2 / 3: tarwe, kool of wortels selecteren.
- E of Spatie: het dichtstbijzijnde gemarkeerde vak bewerken.
  Een leeg vak wordt geplant; nogmaals drukken geeft water. Een rijpe plant
  wordt geoogst en meteen verkocht. Je moet dichtbij het vak staan.
- N bij de voordeur: slapen tot de volgende dag. Bewaterde planten groeien door.
- P: pauzeren; Escape: afsluiten.

Tarwe groeit in 12 seconden (10G), kool in 18 seconden (18G), wortels in
24 seconden (25G). Droge planten groeien niet. Rijpe gewassen schitteren.
Een dag duurt twee minuten; de avond krijgt een donkerder kleurpalet.
Hulp en pauze stoppen de simulatie. Voortgang bestaat alleen tijdens deze sessie.

## Opbouw

- `src/game.rs`: speltoestand, screen-to-isometric besturing, obstakels,
  interacties, groei, economie en gameplaytests.
- `src/scene.rs`: terrein, gesorteerde objecten, dieren, gewassen en interface.
- `src/art.rs`: canvas-tekenhelpers, pixelletters en schaling.
- `src/main.rs`: start met `run_game`.

Alle beelden zijn met de bestaande Canvas API getekend; geen nieuwe
enginefuncties, assets of dependencies toegevoegd. Het project staat onder
`examples/farming_test_game`; de Cargo-workspace verwijst naar die locatie.

```powershell
cargo test -p farming_test_game
cargo clippy -p farming_test_game --no-deps -- -D warnings
```

## FPS-teller en limiet

Rechtsboven staan de gemeten FPS en de ingestelde maximumwaarde. De teller
meet echte tijd tussen draw-callbacks, gemiddeld over minimaal een halve seconde.
Hij blijft werken in het hulpscherm en tijdens pauze. Dit is de renderfrequentie
van de game, geen meting van daadwerkelijk door de monitor getoonde frames.

Standaard is de limiet 60 FPS. Kies bij het starten een waarde van 1 t/m 1000:

```powershell
cargo run -p farming_test_game -- --fps 30
cargo run -p farming_test_game -- --fps 144
cargo run -p farming_test_game -- --fps unlimited
```

`MAX OFF` betekent dat de engine geen FPS-limiet opgelegd krijgt. De werkelijke
FPS kan lager zijn door rendering, systeemcapaciteit of de presentatie van het venster.
De bestaande engine begrenst simulatie-dt op 0,1 seconde; onder 10 FPS kan de
simulatie daarom vertraagd lopen. De FPS-teller gebruikt die dt niet.

De limiet gebruikt uitsluitend `WindowConfig::with_target_fps`. De huidige
API kan deze niet tijdens het spelen veranderen en exposeert geen `[`/`]`
toetsen. Daarom zijn er geen live sneltoetsen toegevoegd. Herstart met een
andere `--fps` waarde om de limiet te veranderen. De engine-API is ongewijzigd.
