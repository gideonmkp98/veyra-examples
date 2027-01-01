# Klavertuin

Klavertuin is een kleine 3D-proeftuin voor Veyra. Loop naar een van de twaalf plantvakken, zaai rapen of pompoenen en oogst wanneer het gewas rijp is. De dichtstbijzijnde akker binnen bereik krijgt een gele rand. Het huisje, de boomstammen, de vijver, het podium en de tuinrand houden de speler tegen. In third person schuift de volgcamera naar voren als een obstakel achter je staat. Het huis, de dennen en de rijpe gewassen gebruiken Sculta-modellen met ingebedde, procedureel getekende PNG-texturen. De bodem, plantvakken en kiemplanten worden in Rust opgebouwd.

```powershell
cargo run --locked -p cozy_farm_3d
```

| Toets | Actie |
|---|---|
| WASD | Loop ten opzichte van de kijkrichting |
| 1 / 2 | Kies raap (6 seconden) of pompoen (11 seconden) |
| Spatie | Plant op een leeg vak of oogst een rijp gewas |
| Pijltjes of slepen met de rechtermuisknop | Kijk rond |
| V | Wissel tussen third person, first person en overzicht |
| F11 | Schakel volledig scherm in of uit |

In overzichtsmodus selecteer je plantvakken met WASD of de pijltjestoetsen. Met V keer je terug naar het personage.

## Eigen model toevoegen

Exporteer vanuit je 3D-editor een statisch model als **glTF 2.0** of **GLB**. Gebruik voor het testpodium een model met de basis op Y=0 en ongeveer één wereldeenheid breed. Een model dat bedoeld is om te importeren heeft driehoeksgeometrie en gebruikt eventueel PNG-basistexturen. Zie het [Veyra-handboek](../../docs/src/meshes3d.md#3-statische-gltf-20--glb-import) voor de precieze ondersteuning.

```powershell
cargo run --locked -p cozy_farm_3d -- --model "C:\pad\naar\model.glb"
```

Het importmodel verschijnt op het houten podium naast de vijver. Bij losse glTF-assets moeten de bijbehorende bestanden naast of onder het glTF-bestand blijven staan.

De spelstatus geldt voor de huidige sessie. De tests voor de groeicyclus en de import gebruiken geen venster:

```powershell
cargo test --locked -p cozy_farm_3d
```

## Sculta-modellen aanpassen

De vier bronbestanden en exports staan in [assets/sculta](assets/sculta). Klavertuin bundelt de GLB-bestanden. Sculta is alleen nodig om ze opnieuw te genereren.

Voer vanuit de workspace-root in PowerShell uit:

```powershell
npm.cmd install --prefix target/sculta-tools --ignore-scripts --save-exact sculta-3d@0.6.0
New-Item -ItemType Directory -Force target/sculta-tools/raw | Out-Null
foreach ($asset in @('cottage', 'pine', 'turnip', 'pumpkin')) {
    $base = "examples/cozy_farm_3d/assets/sculta/$asset"
    $raw = "target/sculta-tools/raw/$asset.glb"
    & target/sculta-tools/node_modules/.bin/sculta.cmd eval --scene --out $raw "$base.sculta"
    if (!$?) { throw "Sculta-export mislukt: $asset" }
    python examples/cozy_farm_3d/assets/sculta/bake_textures.py $raw "$base.glb"
    if (!$?) { throw "Texturebake mislukt: $asset" }
}
cargo test --locked -p cozy_farm_3d
```

Sculta gebruikt Z omhoog in de bronbestanden en exporteert de modellen naar de Y-up-conventie van glTF. De app laadt de exports via dezelfde Veyra-importer als modellen die met `--model` worden opgegeven.

Met Python 3 tekent `bake_textures.py` de materiaalpatronen, voegt UV-coördinaten toe en bundelt de PNG's in het GLB-bestand. De game laadt alleen de gebundelde exports.

Maak optioneel een GPU-preview van de wereld zonder een venster te openen:

```powershell
$env:VEYRA_FARM_PREVIEW = Join-Path (Get-Location) 'target/klavertuin-textures.png'
cargo test --locked -p cozy_farm_3d textured_farm_renders_offscreen -- --ignored
Remove-Item Env:VEYRA_FARM_PREVIEW
```
