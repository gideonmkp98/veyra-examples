# Ion Wake

Start vanuit de workspace met `cargo run -p wgpu_probe`. Vanuit deze map werkt ook `cargo run` als de engine op `../../veyra` staat.

Beweeg met WASD of de pijltjes. Houd spatie ingedrukt om te schieten. Elke vernietigde drone levert een punt op. Botsingen en doorgelaten drones kosten een leven, met één seconde bescherming na schade. Na dertig punten bereiken de drones hun maximale snelheid en frequentie. Druk op R om opnieuw te beginnen of Escape om te stoppen.

## Renderer

De game in src/game.rs levert SpriteDraw-opdrachten via Veyra RenderQueue aan de Renderer. De wgpu 26-backend bewaart de textures en schrijft per zichtbare sprite 32 bytes naar een herbruikbare buffer. Deze groeit vanaf 1.024 sprites. Opeenvolgende sprites met dezelfde texture delen één draw call. De shader maakt de vier hoeken van elke sprite met de vertex-index. PixelViewport schaalt het speelveld van 128 × 72 pixels. winit 0.30 verzorgt het venster en pollster 0.4 wacht op de adapter en het device.

## Controles

- `cargo test -p wgpu_probe` test treffers en het einde van een ronde.
- `cargo run -p wgpu_probe -- --check` vergelijkt de oorspronkelijke statische spookjesscène met Canvas zonder venster. Een adapter is nodig. De tolerantie is één stap per RGB-kanaal.
- `cargo run -p wgpu_probe -- --once` doet die vergelijking en toont één gameframe.
