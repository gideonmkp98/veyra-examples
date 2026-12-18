# Byte Club

Start vanuit de workspace met `cargo run --release -p game_dev_sim`. Start je studio met Enter en klik op de computer. Klik in Byte OS op een gamehoes en kies vervolgens code, graphics of promotie. Na drie werkweken kun je de game uitbrengen. Sluit het venster om te stoppen. De voortgang geldt voor één sessie.

Je begint met $2500 en probeert na drie releases minstens $8000 te hebben. Een project duurt drie tot zeven werkweken. Code en graphics kosten elk $180 per week en bepalen de review. Promotie kost $300 en levert vooral bij goede reviews extra verkopen op. Bij een perfecte score is de basisverkoop 300 voor puzzel, 330 voor arcade en 385 voor avontuur. Fans kopen mee bij volgende releases.

De trend op de dag van uitgave levert 100 extra verkopen op. Een puzzelgame die in week 1 begint en vier weken werk krijgt, verschijnt in week 5, precies aan het begin van de puzzeltrend.

Het kantoor in `office.png` is vooraf gerenderd uit Cartoon Office Pack Free. De originele FBX-bestanden zijn niet nodig. Het bitmaplettertype is aangepast uit het Veyra-voorbeeld `sprite_example`.

## Wegwijs in de broncode

| Bestand in `src/` | Verantwoordelijkheid |
| --- | --- |
| `main.rs` | Verbindt de Veyra-gameloop met invoer, simulatie en beeldopbouw. |
| `catalog.rs` | Bevat de games, taken, doelwaarden, winkelprijzen en verkoopprijs. |
| `studio.rs` | Beheert het budget, de actieve taak, aankopen, releases en het einde van een ronde. |
| `desktop.rs` | Vertaalt invoer naar acties en bepaalt wanneer de spelklok loopt. |
| `desktop/views.rs` | Tekent het hoofdmenu, kantoor en de buitenkant van Byte OS. |
| `desktop/project.rs` | Tekent de gamekeuze, taken en het verkooprapport. |
| `desktop/computer.rs` | Tekent markt, boekhouding en winkel. |
| `desktop/controls.rs` | Tekent knoppen, tijdregeling en prestatietest. |
| `art.rs` en `font.rs` | Schalen en combineren de beelden en tekenen tekst. |
| `performance.rs` | Leest de FPS-optie en meet de frametijd. |

### Een klik volgen

Klik op **Code**. De taakkaart in `desktop/project.rs` koppelt het klikgebied aan `Schedule(Task::Code)`. De methode `Desktop::act` stuurt de taak door naar `Studio::schedule`. Die controleert de resterende weken, het budget en de hoeveelheid werk. Tijdens het spelen geeft `Desktop::tick` de verstreken tijd door aan `Studio::advance`. Pas bij voltooiing betaalt de studio de taak en schuift de kalender een week op.

### Wijzigingen controleren

Pas voor een andere winkelprijs `Upgrade::price` in `catalog.rs` aan. De winkel, aankoopcontrole en boekhouding gebruiken dezelfde prijs. De tests in `studio.rs` controleren de spelregels. In `desktop/tests.rs` staan de tests voor de bediening en de koppeling met de simulatie.

Voer vanuit de workspace `cargo test -p game_dev_sim` uit. Met `cargo test -p game_dev_sim office_to_report` test je specifiek de route van het hoofdmenu naar het eerste verkooprapport.

## Kantoor en Byte OS

Klik op de monitor voor de pc, de telefoon voor de markt, de archiefkast voor de boekhouding, de klok voor pauze of de bureauladen voor de winkel. In de winkel kost de Turbo PC $400 en het modem $650. Het modem levert per volgende release 50 extra verkopen op.

Een taak duurt op 1× veertien seconden, met de Turbo PC negen. De tijd loopt alleen tijdens een taak, ook als je naar kantoor teruggaat. Bij voltooiing betaal je de kosten. Annuleren wist de voortgang van die week en kost niets.

| Toets | Actie |
| --- | --- |
| E | Wisselen tussen computer en kantoor |
| Spatie of P | Pauzeren of hervatten |
| 1, 2, 3 | Hervatten op 1×, 2× of 4× |
| Tab | Hoofdmenu openen of terugkeren |
| Esc | Terug |
| H | Handleiding |
| F3 | FPS en frametijd tonen |
| F11 | Volledig scherm |

## Performance

Kies Performance in het hoofdmenu. Links en rechts wijzigen het aantal bewegende diskettes met 100, met Shift met 1000. Omhoog en omlaag wijzigen het aantal met één. Het maximum is 20.000. De meting toont de gemiddelde frequentie van de game-loop en de bijbehorende frametijd. De studio staat ondertussen stil.

De limiet is standaard 144 FPS. Klik in het hoofdmenu op **MAX** om te wisselen tussen 60, 90, 120, 144, 165, 240, 360 en VRIJ. De instelling geldt voor de huidige sessie. Start bijvoorbeeld met `cargo run --release -p game_dev_sim -- --fps 144` of gebruik `--fps unlimited` voor een test zonder limiet.


## Beeldmateriaal

De game bevat vijf ingebouwde PNG-bestanden. Het kantoor in `office.png` is met Blender Cycles op 2160 × 1680 gerenderd uit de FBX-modellen van Cartoon Office Pack Free. De achtergrond in `skyline.png` en de drie illustraties in `covers.png` zijn met ImageGen gemaakt. De hoesjes staan van boven naar beneden in de volgorde Neon Rush, Block Lab en Moon Bay.

De game schaalt deze beelden bij een wijziging van het vensterformaat en bewaart de uitkomst voor volgende frames. De interface heeft een eigen pixelraster van 1160 × 720. Met F11 kun je de illustraties over de hele breedte bekijken. De skyline vult het scherm en het kantoor behoudt zijn verhoudingen.

## Beeldschermupgrade

Klik op **PC winkel** en koop de Prism 24 voor $500. In het kantoor vervangt de breedbeeldmonitor het oorspronkelijke scherm. De knop **Graphics 2X** halveert de wachttijd voor graphics op alle spelsnelheden. Op 1× duurt een grafische taak 7 seconden of 4,5 seconden met de Turbo PC. De kosten en de verstreken spelweek blijven gelijk. Bij een nieuwe ronde begin je weer met de oude monitor.

Het model staat in [prism24.sculta](assets/prism24.sculta). Sculta MCP 0.4.7 heeft de 18 onderdelen met de tool `eval` en de opties `strict=true` en `scene=true` geëxporteerd naar [prism24.glb](assets/prism24.glb). Blender Cycles heeft met dezelfde camera en verlichting als het oorspronkelijke kantoor de [uitsnede](assets/prism24.png) gemaakt. De game gebruikt deze PNG op positie (320, 140) binnen het kantoor van 720 × 560. Je hebt geen Sculta of Blender nodig om te spelen.

## Moderne bureaustoel

Open **PC winkel** en koop de Aero One voor $350. De stoel vervangt de blauwe bureaustoel en verhoogt de snelheid van codewerk met 25%. Op 1× duurt een codetaak daarmee 11,2 seconden, of 7,2 seconden met de Turbo PC. De kosten en de verstreken spelweek blijven gelijk. De upgrade werkt samen met de Prism 24 en vervalt bij een nieuwe ronde.

Het [Sculta-ontwerp](assets/aero.sculta) bestaat uit 46 onderdelen. De [GLB](assets/aero.glb) dient als bron voor de [Blender-render](assets/aero.png). De game legt de stoel op positie (220, 206) in het oorspronkelijke kantoor, met een uitsparing voor het beeldscherm. Bekijk [beide upgrades in de game](assets/aero-preview.png).
