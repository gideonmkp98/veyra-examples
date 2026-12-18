# Dead Signal

Een zelfstandige top-down zombie-survivalgame voor de huidige Veyra Engine.
Overleef vijf golven om het radiosignaal te herstellen. Geen engine- of
API-wijzigingen en geen externe assets of nieuwe dependencies.

## Starten

Vanuit de workspace:

```powershell
cargo run -p zombie_survival
```

Voor een geoptimaliseerde build of een andere FPS-limiet:

```powershell
cargo run --release -p zombie_survival -- --fps 144
```

`--fps` accepteert 1 t/m 1000 of `unlimited`; standaard 60. De engine stelt
deze limiet bij het starten in. De FPS-teller meet de draw-callbackfrequentie.

## Besturing

- Enter: starten of opnieuw spelen na winst/verlies.
- WASD / pijltjes: bewegen.
- Muis: richten; linkermuisknop vasthouden: schieten.
- R: herladen (1,1 seconde). Een leeg magazijn herlaadt ook automatisch
  wanneer je probeert te schieten. Reservemunitie is onbeperkt.
- Shift: sprinten zolang er stamina is; stamina herstelt zonder sprinten.
- P: pauzeren/hervatten. Escape: afsluiten.

## Spelregels

Vijf golven van 10, 14, 18, 22 en 26 vijanden. Vanaf golf twee verschijnen
snelle runners; vanaf golf drie ook brutes die drie treffers nodig hebben.
Tussen golven krijg je vier seconden rust, 10 gezondheid en bij de volgende
golf een vol magazijn. Elke vierde gedode zombie laat een medkit achter.
Loop eroverheen om maximaal 25 gezondheid terug te krijgen. Medkits verdwijnen
na 18 seconden. Bij volle gezondheid blijven ze liggen.

Vijanden geven contactschade, met een korte herstelperiode tussen treffers.
De terreinranden houden de speler binnen; parkeervakken en het evacuatievak
zijn vloermarkeringen. Wis de laatste golf om te winnen. Geen savegames of audio.

## Implementatie

- `game.rs`: beweging, zombies, golven, swept projectile collision, pickups,
  stamina, herladen en koppeling met `Game`/`Input`.
- `scene.rs`: gecachte terreinlaag, pixelart-personages, effecten en HUD.
- `art.rs`: pixeltekst, tekenhelpers, schaling en muiscoordinaten.
- `performance.rs`: FPS-meting en opstartargumenten.

De logische resolutie is 640x400. De game schaalt met behoud van verhoudingen
(en gehele pixels waar mogelijk). Identieke uitvoerrijen worden gekopieerd;
de achtergrond wordt eenmalig getekend. Er is geen GPU-renderer toegevoegd.
De simulatie gebruikt stappen van maximaal 1/120 seconde; kogels gebruiken
segment/cirkel-intersecties om doorschieten door vijanden te voorkomen.

## Controle

```powershell
cargo test -p zombie_survival
cargo clippy -p zombie_survival --no-deps -- -D warnings
```
