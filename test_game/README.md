# Prism Break - Veyra arcade game

Speelbare Breakout-demo met de nieuwe `Game`, `Input` en `run_game` API.
Breek alle 45 blokken met drie levens. Richt de bal door hem op een andere
plek van het batje te raken. Opeenvolgende blokken leveren een scorebonus
op (maximaal x5); een botsing met het batje reset de keten.

```powershell
cargo run -p test_game
```

- A/D of links/rechts: batje bewegen.
- Spatie of Enter: bal lanceren; na winst/verlies een nieuw spel klaarzetten.
- P: pauzeren of hervatten.
- R: direct opnieuw beginnen.
- Escape: afsluiten.

De beste score blijft tijdens deze sessie behouden. De bal wordt geleidelijk
sneller. De neonstijl, pixelletters, balspoor en impactdeeltjes gebruiken
uitsluitend de bestaande Canvas API. Het speelveld blijft 960x640 en schaalt
mee met het venster, met behoud van verhoudingen.

`src/game.rs` bevat de speltoestand, inputkoppeling, botsingen en tests.
`src/scene.rs` tekent de actuele toestand. De physics deelt elke update op
in stappen van maximaal 1/240 seconde om doorschieten door blokken te voorkomen.

Controle:

```powershell
cargo test -p test_game
cargo clippy -p test_game --no-deps -- -D warnings
```
