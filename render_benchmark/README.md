# Veyra Renderbench

Vanuit de Cargo-workspace op een machine met een grafische adapter:

```powershell
cargo run --release -p render_benchmark -- --full
Start-Process examples/render_benchmark/results/full/index.html
```

Zonder --full draait de snelle proef (720p, 100 en 1.000 sprites, 30 frames). De volledige reeks gebruikt 720p, 1080p en 2160p met 100, 1.000, 10.000 en 100.000 sprites en 120 frames. Alle runs zijn headless. Opties zijn combineerbaar.

| Optie | Effect |
|---|---|
| --headless | Expliciet zonder venster, ook de standaard |
| --frames=300 | Pas het aantal gemeten frames per reeks aan |
| --cpu-only | Alleen Canvas, zonder adapter of pixelcontrole |
| --out=MAP | Kies een eigen uitvoermap voor meting of rapport, bijvoorbeeld `--out=examples/render_benchmark/results/windows-dx12` |
| --report | Bouw HTML opnieuw uit het bestaande JSON-bestand van dit profiel |

Elk profiel schrijft results.json en index.html in results/quick, results/full, results/cpu-quick of results/cpu-full. Herhaling overschrijft dat profiel. Bewaar de JSON apart voor historische vergelijkingen. De HTML werkt offline en bevat de ruwe frametijden in milliseconden. Het JSON-bestand bevat ook de backend, drivergegevens, architectuur en grootste RGB-afwijking van het referentiebeeld per combinatie.

## Methode

De benchmark gebruikt de publieke GPU-renderer van Veyra. Selecteer in PowerShell de API met `$env:WGPU_BACKEND = "dx12"` of `"vulkan"`. Op macOS kiest `WGPU_BACKEND=metal` Metal. Het dashboard vermeldt de daadwerkelijk gekozen adapter en API. Per scène gebruiken beide renderers dezelfde vaste seed (42), dezelfde SpriteDraw-volgorde en dezelfde logische pixels. Voor elke vergelijking wordt het eerste beeld teruggelezen en met Canvas vergeleken. Meer dan één intensiteitsstap verschil per RGB-kanaal breekt de run af.

- Statisch en beweging gebruiken 16 × 16 sprites met een transparante hoek. Beweging verschuift horizontaal per frame.
- Transparant gebruikt dezelfde beweging met alpha 128/255.
- Particles zijn bewegende 4 × 4 sprites met alpha 128/255.
- ParticleEmitter meet de echte `veyra::ParticleEmitter` met vaste seed, zwaartekracht, kleurverloop en `update(1/60)` één keer per simulatiestap.
- Tilemap gebruikt een regelmatig raster van 16 × 16 tegels. Bij meer opdrachten dan zichtbare tegels worden extra lagen getekend. Dit meet tekenwerk met alle tegels in beeld.

Na vijf opwarmframes meet de timer het leegmaken en tekenen van de render target. De GPU-meting omvat instances opbouwen, uploaden, één draw call per aaneengesloten reeks met dezelfde texture en wachten op GPU-voltooiing. Beweging, assets laden, pixelcontrole en presentatie vallen buiten die timer. FPS is 1000 gedeeld door de gemiddelde frametijd in ms. De 1% low gebruikt het gemiddelde van de traagste 1% naar boven afgerond. P99 gebruikt de nearest-rank-methode.

## Interpretatie

Dit is de renderlatentie van één frame zonder overlap. Een spel kan meerdere frames tegelijk verwerken. Gebruik voor regressietests dezelfde releasebuild-instellingen, driver, energie-instellingen en machine. Herhaal de reeks bij weinig achtergrondactiviteit. Gebruik bij voorkeur minstens 1.000 frames voor stabielere staartmetingen.

CPU-belasting meet procestijd gedeeld door verstreken tijd over de meetlus inclusief beweging. Eén volledig gebruikte logische kern is 100%. De timer kan voor korte reeksen 0% tonen. RAM is resident procesgeheugen na de reeks, inclusief gedeelde buffers en de andere backend. Optionele NVIDIA NVML-waarden zijn kaartbrede momentopnamen na elke reeks, inclusief andere processen. Ze kunnen achterlopen en zijn geen piekmetingen. Zonder overeenkomstige NVIDIA-kaart blijven die velden leeg.

## Instancing vergelijken

De vijf synthetische scènes gebruiken elk één texture. Daardoor kan wgpu alle sprites per scène in één draw call tekenen. Bij afwisselende textures in een game ontstaan meer draw calls. De renderer behoudt de volgorde voor alpha blending en slaat onzichtbare sprites over.

Met de oorspronkelijke GPU-meting in results/baseline/results.json toont het dashboard een extra vergelijking voor hetzelfde apparaat, buildprofiel, aantal frames en aantal reeksen. De historische vergelijking omvat statisch, beweging, synthetische particles en tilemap. Het oude profiel tekende de transparante scène stilstaand en bevatte geen echte emitter. De oorspronkelijke renderer tekende één keer per sprite. Voer `cargo run --release -p render_benchmark -- --full --report` uit om de vergelijking opnieuw te genereren. De resultaten staan lokaal buiten Git.

Draai `cargo test -p wgpu_probe --lib -- --ignored` met een GPU voor de vergelijking van overlappende textures, flips, clipping, groei van de buffer en een leeg frame.
