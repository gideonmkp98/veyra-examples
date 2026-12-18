# Shardfall

Een 1-tegen-1 MOBA in Veyra. Start vanuit de hoofdmap met `cargo run --release -p shardfall`. Alle afbeeldingen zijn in de executable opgenomen.

Kies met 1 of 2 je held of klik op een kaart. Je speelt links in het blauw. De computer bestuurt de andere held. Volg de blauwe troepen, vernietig de rode toren en breek daarna de vijandelijke kern. De rode cirkel rond de toren geeft het aanvalsbereik aan. De toren kiest eerst troepen binnen bereik. Je herstelt bij je eigen kern.

Klik om te lopen of houd rechts ingedrukt om de muis te volgen. Spatie stopt je held. Je valt vanzelf aan binnen de witte cirkel. Richt met de muis en druk op een toets om een vaardigheid te gebruiken. Buiten bereik valt de aanval op de grens van het bereik.

| Toets | Kiro, duellist | Vesper, magier |
| --- | --- | --- |
| Q | Zwaardslag richting cursor | Vuurbol met korte vertraging |
| W | Blokkeer 75% schade gedurende 2,6 seconden | Herstel 135 HP |
| E | Spring en raak vijanden bij de landing | Teleporteer richting cursor |
| R | Wervelaanval rondom jezelf | Meteoor die na 0,85 seconden inslaat |

Elke negen seconden vertrekken nieuwe troepen. Ze worden tijdens het spel sterker. Na een nederlaag in een gevecht keer je na 5 tot 21 seconden terug. Alleen het verlies van de kern beslist het duel.

P pauzeert en toont de vaardigheden. F11 wisselt volledig scherm. Esc gaat direct terug naar de heldenkeuze.

## Code

- `battle.rs` bevat de simulatie, computerbesturing en tests. De simulatie draait op 60 vaste stappen per seconde.
- `main.rs` koppelt Veyra-invoer aan de wedstrijd en schaalt het beeld.
- `view.rs` projecteert het grondvlak en tekent sprites in dieptevolgorde, effecten en menu's.
- `art.rs` leest de originele, met ImageGen gemaakte spritebladen en arena. `font.rs` gebruikt het bitmaplettertype uit het Game Dev Sim-voorbeeld.

Voer `cargo test -p shardfall` uit voor de simulatie. Met `cargo test -p shardfall preview -- --ignored` schrijf je een wedstrijdbeeld naar `examples/shardfall/preview.png`.

![Wedstrijdbeeld](preview.png)
