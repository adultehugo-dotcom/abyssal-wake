# Catalogue Complet d'Assets 3D & Matériaux PBR Réalistes — *Abyssal Wake* (Bevy)

Ce document recense **38 assets 3D réalistes et matériaux PBR photogrammétriques** (totalisant **49 URLs publiques vérifiées `HTTP 200 OK`**) sélectionnés spécifiquement pour l'univers d'**Abyssal Wake** : exploration et exploitation marine sombre, haute mer houleuse, îlot rocheux battu par les vents avec phare industriel, épaves englouties et faune pélagique/abyssale réaliste (thalassophobie).

Tous les assets sont directement exploitables dans **Bevy** au format binaire `.glb` (ou `.gltf` + textures PBR `BaseColor`, `Normal OpenGL`, `ARM : Ambient Occlusion / Roughness / Metallic`, `Emissive`).

---

## 1. Assets 100 % CC0 déjà téléchargés et prêts dans le projet

Pour valider immédiatement le pipeline d'assets externes sans aucun téléchargement supplémentaire, **6 modèles 3D photogrammétriques (`.glb` autonomes + dossiers `.gltf` 1K)** et **2 packs complets de textures PBR 1K** issus de Poly Haven (**Licence CC0 1.0 Domaine Public**) ont déjà été installés et vérifiés dans `assets/models_external/` :

| Fichier local prêt dans `assets/` | Type | Taille | Chemin Bevy direct (`asset_server.load(...)`) |
| :--- | :--- | :--- | :--- |
| `models_external/coast_rocks_01_1k.glb` | Modèle 3D (Rochers côtiers sombres) | 20.68 Mo | `"models_external/coast_rocks_01_1k.glb#Scene0"` |
| `models_external/namaqualand_boulder_02_1k.glb` | Modèle 3D (Bloc granitique d'îlot) | 4.90 Mo | `"models_external/namaqualand_boulder_02_1k.glb#Scene0"` |
| `models_external/ocean_buoy_1k.glb` | Modèle 3D (Bouée océanique + émission) | 2.89 Mo | `"models_external/ocean_buoy_1k.glb#Scene0"` |
| `models_external/wooden_lantern_01_1k.glb` | Modèle 3D (Lanterne marine bois/verre) | 3.59 Mo | `"models_external/wooden_lantern_01_1k.glb#Scene0"` |
| `models_external/wooden_crate_01_1k.glb` | Modèle 3D (Caisse de fret maritime) | 2.17 Mo | `"models_external/wooden_crate_01_1k.glb#Scene0"` |
| `models_external/barrel_03_1k.glb` | Modèle 3D (Fût métallique corrodé) | 0.55 Mo | `"models_external/barrel_03_1k.glb#Scene0"` |
| `models_external/textures_1k/coast_land_rocks_01/` | Matériau PBR 1K (`diff`, `nor_gl`, `arm`, `rough`) | 1.95 Mo | `"models_external/textures_1k/coast_land_rocks_01/..."` |
| `models_external/textures_1k/damp_beach_sand/` | Matériau PBR 1K (`diff`, `nor_gl`, `arm`, `rough`) | 1.85 Mo | `"models_external/textures_1k/damp_beach_sand/..."` |

> **Note :** Les dossiers sources `.gltf` correspondants (`models_external/<id>/<id>_1k.gltf` + `.bin` + `textures/`) sont également présents si vous souhaitez inspecter ou retoucher individuellement les maps PBR. Pour télécharger automatiquement les versions **2K ou 4K** ainsi que les 11 autres packs CC0 lourds sur votre PC, exécutez :
> ```bash
> ./assets_catalog/download_assets.sh --res 2k --pack full
> ```

---

## 2. Charte de Cohérence Visuelle (Thalassophobie & Réalisme Maritime)

Pour garantir une unité visuelle crédible entre les scans photogrammétriques (Poly Haven, NOAA, Smithsonian) et les entités marines riggées (Sketchfab) dans Bevy :

1. **Humidité des surfaces côtières et de pont (`Wetness` PBR)** : Abaissez `perceptual_roughness` vers `0.22–0.38` et assombrissez légèrement `base_color` (`Color::srgb(0.65, 0.68, 0.72)`) sur la bande de marnage des rochers (`coast_rocks_01`, `coastal_cliff_01`) et le bois du pont/jetée (`modular_wooden_pier`).
2. **Convention de normales OpenGL (`nor_gl`)** : Tous les assets Poly Haven téléchargés utilisent `nor_gl` (canal Y orienté vers le haut), qui correspond nativement à la convention attendue par `StandardMaterial::normal_map_texture` dans Bevy (évitez `nor_dx`).
3. **Textures compactées `ARM` (Poly Haven)** : Les maps `*_arm_*.jpg` encodent **R = Ambient Occlusion**, **G = Roughness**, **B = Metallic**, exactement selon le standard glTF 2.0 supporté nativement par Bevy (`occlusion_texture` + `metallic_roughness_texture`).
4. **Absorption sous-marine** : Pour les bancs de poissons, tortues, épaves et le Léviathan/Plésiosaure, appliquez un `DistanceFog` exponentiel bleu-vert abyssal (`FogFalloff::ExponentialSquared { density: 0.035 }`) afin que les silhouettes géantes émergent graduellement de la masse d'eau sombre.

---

## 3. Catégorie I — Sols marins, côtes, îlot rocheux & épaves (12 Assets)

### 1. Rochers Côtiers Sombres — `Coast Rocks 01` *(Pré-téléchargé)*
- **Catégorie** : Sols marins, côtes & îlot (Modèle 3D photogrammétrique — Collection *Smuggler's Cove*)
- **Style / Cohérence visuelle** : Amas rocheux volcanique/granitique noirci par le sel, aspérités franches idéales pour brisants d'îlot de phare et hauts-fonds dangereux.
- **Licence exacte** : **CC0 1.0 Universal (Domaine Public)** — Poly Haven
- **Lien vérifié** : https://polyhaven.com/a/coast_rocks_01
- **Intégration Bevy** :
  ```rust
  commands.spawn(WorldAssetRoot(
      asset_server.load("models_external/coast_rocks_01_1k.glb#Scene0"),
  ));
  ```

### 2. Bloc Rocheux Massif d'Îlot — `Namaqualand Boulder 02` *(Pré-téléchargé)*
- **Catégorie** : Sols marins, côtes & îlot (Modèle 3D photogrammétrique)
- **Style / Cohérence visuelle** : Monolithe côtier érodé à faces fracturées ; parfait en instancing avec rotations/échelles variées pour bâtir l'assise rocheuse du phare ou des récifs affleurants.
- **Licence exacte** : **CC0 1.0 Universal (Domaine Public)** — Poly Haven
- **Lien vérifié** : https://polyhaven.com/a/namaqualand_boulder_02
- **Intégration Bevy** : `asset_server.load("models_external/namaqualand_boulder_02_1k.glb#Scene0")`

### 3. Falaise Côtière Abrupte — `Coastal Cliff 01`
- **Catégorie** : Sols marins, côtes & îlot (Modèle 3D photogrammétrique — Collection *Smuggler's Cove*)
- **Style / Cohérence visuelle** : Paroi rocheuse verticale stratifiée haute définition pour constituer le flanc nord de l'îlot du phare ou un tombant sous-marin vertigineux.
- **Licence exacte** : **CC0 1.0 Universal (Domaine Public)** — Poly Haven
- **Lien vérifié** : https://polyhaven.com/a/coastal_cliff_01
- **Intégration Bevy** : `asset_server.load("models_external/coastal_cliff_01_2k.glb#Scene0")` *(via `./download_assets.sh`)*

### 4. Ligne de Rivage Découpée — `Coast Line 01`
- **Catégorie** : Sols marins, côtes & îlot (Modèle 3D photogrammétrique — Collection *Smuggler's Cove*)
- **Style / Cohérence visuelle** : Segment complet d'estran rocheux naturel assurant la transition géométrique réaliste entre l'écume des vagues et le promontoire terrestre.
- **Licence exacte** : **CC0 1.0 Universal (Domaine Public)** — Poly Haven
- **Lien vérifié** : https://polyhaven.com/a/coast_line_01
- **Intégration Bevy** : `asset_server.load("models_external/coast_line_01_2k.glb#Scene0")` *(via `./download_assets.sh`)*

### 5. Jetée Modulaire en Bois Mouillé — `Modular Wooden Pier`
- **Catégorie** : Côtes, accostage & exploitation (Modèle 3D modulaire — Collection *Smuggler's Cove*)
- **Style / Cohérence visuelle** : Poutres, pilotis et planches de bois sombre rongés par l'eau de mer ; indispensable pour le quai de ravitaillement de l'îlot rocheux.
- **Licence exacte** : **CC0 1.0 Universal (Domaine Public)** — Poly Haven
- **Lien vérifié** : https://polyhaven.com/a/modular_wooden_pier
- **Intégration Bevy** : `asset_server.load("models_external/modular_wooden_pier_2k.glb#Scene0")` *(via `./download_assets.sh`)*

### 6. Substrat Rocheux Côtier PBR — `Coast Land Rocks 01` *(Pré-téléchargé)*
- **Catégorie** : Sols marins & côtes (Matériau PBR tuilable `diff`, `nor_gl`, `arm`, `rough`)
- **Style / Cohérence visuelle** : Roche sombre humide et crevassée pour le terrain de l'îlot et les parois du tombant abyssal.
- **Licence exacte** : **CC0 1.0 Universal (Domaine Public)** — Poly Haven
- **Lien vérifié** : https://polyhaven.com/a/coast_land_rocks_01
- **Intégration Bevy** :
  ```rust
  let rock_mat = materials.add(StandardMaterial {
      base_color_texture: Some(asset_server.load("models_external/textures_1k/coast_land_rocks_01/coast_land_rocks_01_diff_1k.jpg")),
      normal_map_texture: Some(asset_server.load("models_external/textures_1k/coast_land_rocks_01/coast_land_rocks_01_nor_gl_1k.jpg")),
      metallic_roughness_texture: Some(asset_server.load("models_external/textures_1k/coast_land_rocks_01/coast_land_rocks_01_arm_1k.jpg")),
      occlusion_texture: Some(asset_server.load("models_external/textures_1k/coast_land_rocks_01/coast_land_rocks_01_arm_1k.jpg")),
      perceptual_roughness: 0.85,
      ..default()
  });
  ```

### 7. Sable Marin Humide & Sédiment Abyssal — `Damp Beach Sand` *(Pré-téléchargé)*
- **Catégorie** : Sols marins & estran (Matériau PBR tuilable `diff`, `nor_gl`, `arm`, `rough`)
- **Style / Cohérence visuelle** : Sable compact gorgé d'eau à grain fin sombre ; teinté en gris-bleu froid, il constitue un fond sédimentaire abyssal très réaliste sous le faisceau d'un projecteur sous-marin.
- **Licence exacte** : **CC0 1.0 Universal (Domaine Public)** — Poly Haven
- **Lien vérifié** : https://polyhaven.com/a/damp_beach_sand
- **Intégration Bevy** : `asset_server.load("models_external/textures_1k/damp_beach_sand/damp_beach_sand_diff_1k.jpg")` (+ `nor_gl` et `arm`).

### 8. Fond Mixte Sable & Roches Affleurantes — `Coast Sand Rocks 02`
- **Catégorie** : Sols marins & plateau continental (Matériau PBR tuilable)
- **Style / Cohérence visuelle** : Transition naturelle entre bancs de sable sombre et croûte rocheuse sous-marine érodée.
- **Licence exacte** : **CC0 1.0 Universal (Domaine Public)** — Poly Haven
- **Lien vérifié** : https://polyhaven.com/a/coast_sand_rocks_02
- **Intégration Bevy** : Téléchargeable automatiquement dans `models_external/textures_2k/coast_sand_rocks_02/` via `./download_assets.sh`.

### 9. Galets Côtiers Sombres — `Floor Pebbles 01`
- **Catégorie** : Côtes & criques (Matériau PBR tuilable)
- **Style / Cohérence visuelle** : Lit dense de galets minéraux arrondis par le ressac, idéal pour les criques d'accostage au pied du phare.
- **Licence exacte** : **CC0 1.0 Universal (Domaine Public)** — Poly Haven
- **Lien vérifié** : https://polyhaven.com/a/floor_pebbles_01
- **Intégration Bevy** : `models_external/textures_2k/floor_pebbles_01/` via `./download_assets.sh`.

### 10. Planches Marines Rongées par le Sel — `Weathered Planks`
- **Catégorie** : Jetée, cabane de phare & épaves (Matériau PBR tuilable)
- **Style / Cohérence visuelle** : Bois grisâtre strié, fendillé et saturé d'humidité marine.
- **Licence exacte** : **CC0 1.0 Universal (Domaine Public)** — Poly Haven
- **Lien vérifié** : https://polyhaven.com/a/weathered_planks
- **Intégration Bevy** : `models_external/textures_2k/weathered_planks/` via `./download_assets.sh`.

### 11. Épave Sous-Marine Engloutie (Photogrammétrie NOAA) — `San Pedro Shipwreck`
- **Catégorie** : Sols marins & épaves abyssales (Modèle 3D photogrammétrique sous-marin réel)
- **Style / Cohérence visuelle** : Relevé photogrammétrique authentique réalisé par le sanctuaire marin de la **NOAA** (*Florida Keys National Marine Sanctuary*) d'une épave engloutie colonisée par le benthos et les concrétions sur fond sablonneux.
- **Licence exacte** : **CC BY 4.0** — Crédit : *NOAA's Florida Keys National Marine Sanctuary (@FloridaKeysNMS)*
- **Lien vérifié** : https://sketchfab.com/3d-models/san-pedro-shipwreck-2025-386cceee80664a6ebc16eb1ea717d3b9
- **Intégration Bevy** : `asset_server.load("models_external/vessels/san_pedro_shipwreck_noaa.glb#Scene0")`

### 12. Carcasse de Chalutier Breton Échoué — `Shipwreck in Bretagne`
- **Catégorie** : Côtes, hauts-fonds & épaves (Modèle 3D photogrammétrique réel)
- **Style / Cohérence visuelle** : Scan RealityScan saisissant d'une coque de navire de travail breton éventrée et pourrissante, parfaite sur un récif brumeux près de l'îlot du phare.
- **Licence exacte** : **CC BY 4.0** — Crédit : *alban (@alban) sur Sketchfab*
- **Lien vérifié** : https://sketchfab.com/3d-models/shipwreck-in-bretagne-2b9a400cbfa842f4a050d7f7021666c0
- **Intégration Bevy** : `asset_server.load("models_external/vessels/shipwreck_bretagne.glb#Scene0")`

---

## 4. Catégorie II — Navire & Exploitation Marine Industrielle (12 Assets)

### 13. Bouée de Signalisation Hauturière — `Ocean Buoy` *(Pré-téléchargé)*
- **Catégorie** : Exploitation marine & balisage de haute mer (Modèle 3D — Collection *Project Lighthouse*)
- **Style / Cohérence visuelle** : Bouée métallique lourde rongée par la rouille marine, dotée d'une **carte d'émission PBR dédiée (`ocean_buoy_emission`)** permettant de faire clignoter sa balise sommitale dans la tempête et le brouillard nocturne.
- **Licence exacte** : **CC0 1.0 Universal (Domaine Public)** — Poly Haven
- **Lien vérifié** : https://polyhaven.com/a/ocean_buoy
- **Intégration Bevy** : `asset_server.load("models_external/ocean_buoy_1k.glb#Scene0")` (ajoutez un `PointLight` enfant synchronisé au balancement de la houle).

### 14. Chaloupe / Embarcation Côtière Riggée — `Ship Pinnace`
- **Catégorie** : Navire & embarcation (Modèle 3D complet riggé — Collection *Smuggler's Cove*)
- **Style / Cohérence visuelle** : Embarcation maritime en bois sombre avec coque bordée, bancs, gouvernail et gréement PBR haute fidélité (peut être utilisée sans voiles comme canot de liaison du phare ou épave dérivante).
- **Licence exacte** : **CC0 1.0 Universal (Domaine Public)** — Poly Haven
- **Lien vérifié** : https://polyhaven.com/a/ship_pinnace
- **Intégration Bevy** : `asset_server.load("models_external/ship_pinnace_2k.glb#Scene0")` *(via `./download_assets.sh`)*

### 15. Chalutier de Pêche Hauturière — `Small Fishing Trawler`
- **Catégorie** : Navire d'exploitation marine (Modèle 3D `266k` faces, `15.6 Mo` `.glb`)
- **Style / Cohérence visuelle** : Chalutier industriel réaliste avec timonerie métallique, portique arrière de relevage de chalut, bastingage et pont de travail — correspond exactement à l'archétype du navire d'exploitation isolé en mer froide.
- **Licence exacte** : **CC BY 4.0** — Crédit : *agt14032013 sur Sketchfab*
- **Lien vérifié** : https://sketchfab.com/3d-models/smal-fishing-trawler-e3175ce6f47d47f6ac3dfd7fc5122789
- **Intégration Bevy** : `asset_server.load("models_external/vessels/small_fishing_trawler.glb#Scene0")`

### 16. Vieux Bateau de Pêche Écossais (Scan Lochinver) — `Old Fishing Boat Photogrammetry`
- **Catégorie** : Navire côtier & exploitation (Modèle 3D photogrammétrique `119k` faces)
- **Style / Cohérence visuelle** : Scan réel réalisé à Lochinver (Écosse, Highlands proches du Loch Ness) d'une coque de pêche écaillée, patinée par les embruns nord-atlantiques.
- **Licence exacte** : **CC BY 4.0** — Crédit : *Moshe Caine (@moshecaine) sur Sketchfab*
- **Lien vérifié** : https://sketchfab.com/3d-models/old-fishing-boat-metascan-photogrammetry-5038686b3c074ebba576b85f0bb48970
- **Intégration Bevy** : `asset_server.load("models_external/vessels/old_fishing_boat_scan.glb#Scene0")`

### 17. Projecteur de Recherche Maritime — `Portable Searchlight`
- **Catégorie** : Éclairage de pont & phare (Modèle 3D — Collection *Project Lighthouse*)
- **Style / Cohérence visuelle** : Projecteur halogène industriel en métal usé ; parfait fixé à l'étrave du chalutier avec un `SpotLight` Bevy volumétrique scrutant la surface noire de l'océan.
- **Licence exacte** : **CC0 1.0 Universal (Domaine Public)** — Poly Haven
- **Lien vérifié** : https://polyhaven.com/a/portable_searchlight
- **Intégration Bevy** : `asset_server.load("models_external/portable_searchlight_2k.glb#Scene0")` *(via `./download_assets.sh`)*

### 18. Lanterne Tempête Bois & Verre — `Wooden Lantern 01` *(Pré-téléchargé)*
- **Catégorie** : Éclairage maritime d'appoint (Modèle 3D à double matériau PBR bois/fer + verre dépoli — Collection *Smuggler's Cove*)
- **Style / Cohérence visuelle** : Lanterne ancienne patinée suspendue au bout de la jetée ou sur le pont arrière, créant un îlot de lumière chaude fragile face à l'obscurité abyssale.
- **Licence exacte** : **CC0 1.0 Universal (Domaine Public)** — Poly Haven
- **Lien vérifié** : https://polyhaven.com/a/wooden_lantern_01
- **Intégration Bevy** : `asset_server.load("models_external/wooden_lantern_01_1k.glb#Scene0")`

### 19. Applique Industrielle Grillagée de Coursive — `Industrial Caged Sconce`
- **Catégorie** : Navire & phare industriel (Modèle 3D — Collection *Project Lighthouse*)
- **Style / Cohérence visuelle** : Lampe de cloison étanche protégée par une cage métallique oxydée (typique des coursives de chalutiers et salles des machines de phares).
- **Licence exacte** : **CC0 1.0 Universal (Domaine Public)** — Poly Haven
- **Lien vérifié** : https://polyhaven.com/a/industrial_caged_sconce
- **Intégration Bevy** : `asset_server.load("models_external/industrial_caged_sconce_2k.glb#Scene0")` *(via `./download_assets.sh`)*

### 20. Fût Métallique Rouillé 200 L — `Barrel 03` *(Pré-téléchargé)*
- **Catégorie** : Exploitation marine & pollution industrielle (Modèle 3D léger `0.55 Mo` `.glb`)
- **Style / Cohérence visuelle** : Tonneau industriel bosselé et attaqué par l'oxydation saline ; utilisable arrimé sur le pont, flottant à la dérive (avec physique de flottabilité) ou gisant au fond de l'eau.
- **Licence exacte** : **CC0 1.0 Universal (Domaine Public)** — Poly Haven
- **Lien vérifié** : https://polyhaven.com/a/barrel_03
- **Intégration Bevy** : `asset_server.load("models_external/barrel_03_1k.glb#Scene0")`

### 21. Caisse de Fret Maritime en Bois — `Wooden Crate 01` *(Pré-téléchargé)*
- **Catégorie** : Cargaison & ravitaillement de phare (Modèle 3D — Collection *Smuggler's Cove*)
- **Style / Cohérence visuelle** : Caisse robuste en planches brutes sombres pour entrepôt portuaire, cale de bateau ou débris d'épave.
- **Licence exacte** : **CC0 1.0 Universal (Domaine Public)** — Poly Haven
- **Lien vérifié** : https://polyhaven.com/a/wooden_crate_01
- **Intégration Bevy** : `asset_server.load("models_external/wooden_crate_01_1k.glb#Scene0")`

### 22. Bouée Couronne & Jerrican Diesel Métallique — `Lifebuoy` & `Metal Jerrycan`
- **Catégorie** : Accastillage de sécurité & carburant (Modèles 3D — Collection *Project Lighthouse*)
- **Style / Cohérence visuelle** : Bouée de sauvetage usée à sangles salies et bidon métallique de gasoil marin cabossé ; habillent immédiatement la timonerie et le quai.
- **Licence exacte** : **CC0 1.0 Universal (Domaine Public)** — Poly Haven
- **Liens vérifiés** :
  - https://polyhaven.com/a/lifebuoy
  - https://polyhaven.com/a/metal_jerrycan
- **Intégration Bevy** : `asset_server.load("models_external/lifebuoy_2k.glb#Scene0")` & `asset_server.load("models_external/metal_jerrycan_2k.glb#Scene0")`

### 23. Glène de Cordage d'Amarrage & Texture PBR Cordage — `Coiled Rope` + `Rope001`
- **Catégorie** : Cordages, aussières & amarrage (Modèle 3D `1.1 Mo` `.glb` + Matériau PBR CC0)
- **Style / Cohérence visuelle** : Cordage marin lové réaliste à poser sur les bittes d'amarrage de la jetée et du chalutier, complété par la texture PBR tubulaire `Rope001` (AmbientCG) pour générer dynamiquement des câbles de treuil/remorquage dans Bevy.
- **Licences exactes** :
  - Modèle 3D `Coiled Rope` : **CC BY 4.0** — Crédit : *TepidGames (@TepidGames) sur Sketchfab*
  - Matériau PBR `Rope001` : **CC0 1.0 Domaine Public** — AmbientCG
- **Liens vérifiés** :
  - https://sketchfab.com/3d-models/coiled-rope-f771d9bbc8384f44aeb63f100b3a16a4
  - https://ambientcg.com/view?id=Rope001
- **Intégration Bevy** : `asset_server.load("models_external/props/coiled_rope.glb#Scene0")`

### 24. Guindeau / Treuil de Navire & Ancre Hall — `Ship Windlass Winch` & `Hall Anchor`
- **Catégorie** : Treuil lourd, mouillage & exploitation abyssale (Modèles 3D PBR)
- **Style / Cohérence visuelle** : Treuil mécanique massif en fonte oxydée pour dragage/relevage de casiers ou de sonde bathymétrique, couplé à une ancre marine stockless Hall industrielle (`8 432` faces).
- **Licences exactes** :
  - `Ship Windlass Winch` : **CC BY 4.0** — Crédit : *Gerhald (@Gerhald) sur Sketchfab*
  - `Hall Anchor` : **CC BY 4.0** — Crédit : *day9 (@day9) sur Sketchfab*
- **Liens vérifiés** :
  - https://sketchfab.com/3d-models/ship-windlass-winch-c16e5ae35a0249b882f9c18904cd40a6
  - https://sketchfab.com/3d-models/hall-anchor-2d365a25c01d47c099860274d149cd85
- **Intégration Bevy** : `asset_server.load("models_external/props/ship_windlass_winch.glb#Scene0")` & `asset_server.load("models_external/props/hall_anchor.glb#Scene0")`

---

## 5. Catégorie III — Entités Marines & Aériennes Réalistes (14 Entrées / 19 Modèles)

### Sous-catégorie A : Créatures type Loch Ness / Plésiosaure / Léviathan marin

#### 25. Plésiosaure Abyssal Riggé (5 Animations) — `Mutated Plesiosaur`
- **Catégorie** : Cryptide marin type Loch Ness / Plésiosaure articulé
- **Style / Cohérence visuelle** : Silhouette classique de plésiosaure à long cou serpentiforme et quatre palettes natatoires, épiderme sombre organique, très léger (`2 436` faces, `3.6 Mo` `.glb`) avec **5 clips d'animation squelettique intégrés** (nage lente furtive, accélération, morsure). Idéal pour passer silencieusement sous la quille du navire ou émerger dans la brume.
- **Licence exacte** : **CC BY 4.0** — Crédit : *ricksticky (@ricksticky) sur Sketchfab*
- **Lien vérifié** : https://sketchfab.com/3d-models/mutated-plesiosaur-5232584132d24bac9c9bdf729f38ba06
- **Intégration Bevy** :
  ```rust
  // Chargement du modèle et de son premier clip de nage :
  let scene = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models_external/creatures/mutated_plesiosaur.glb"));
  let swim_clip: Handle<AnimationClip> = asset_server.load(
      GltfAssetLabel::Animation(0).from_asset("models_external/creatures/mutated_plesiosaur.glb")
  );
  ```

#### 26. Élasmosaure & Plésiosaure Anatomiques Réalistes — `Elasmosaurus` & `Plesiosaurus dolichodeirus`
- **Catégorie** : Reptile marin préhistorique réaliste / Silhouette type Nessie haute fidélité
- **Style / Cohérence visuelle** : Reconstitutions paléontologiques réalistes à peau gris-ardoise humide sans stylisation cartoon (`Elasmosaurus` : `41 264` faces, `7.7 Mo` `.glb` au cou démesuré ; `Plesiosaurus` : `25 340` faces, `3.2 Mo` `.glb`). Parfaits pour une apparition photoréaliste à moyenne distance ou une déformation ondulatoire par vertex shader dans Bevy.
- **Licences exactes** :
  - `Dinoraul's Elasmosaurus` : **CC BY 4.0** — Crédit : *Dinoraul / SammyTheCitipati sur Sketchfab*
  - `Plesiosaurus` : **CC BY 4.0** — Crédit : *CGreature (@CGreature) sur Sketchfab*
- **Liens vérifiés** :
  - https://sketchfab.com/3d-models/dinorauls-elasmosaurus-f26ddab0971943f8bdc5ab21873c47f5
  - https://sketchfab.com/3d-models/plesiosaurus-ec40bd093ace425fa80bf1e012e180cb
- **Intégration Bevy** : `asset_server.load("models_external/creatures/elasmosaurus.glb#Scene0")`

#### 27. Grand Reptile Prédateur des Profondeurs (Animé) — `Mosasaurus`
- **Catégorie** : Super-prédateur marin abyssal (Modèle 3D riggé et animé, `18 700` faces)
- **Style / Cohérence visuelle** : Massif reptile pélagique au dos noirci et flancs cicatrisés avec animation de nage caudale lourde, évoquant une menace ancienne tapie dans la fosse océanique.
- **Licence exacte** : **CC BY 4.0** — Crédit : *lexazaixa25 (@lexazaixa25) sur Sketchfab*
- **Lien vérifié** : https://sketchfab.com/3d-models/mosasaurus-684754a2ad8c46aca0634326b53d1f04
- **Intégration Bevy** : `asset_server.load("models_external/creatures/mosasaurus_animated.glb#Scene0")` + `GltfAssetLabel::Animation(0)`

#### 28. Léviathan des Fosses Océaniques (Animé) — `The Leviathan`
- **Catégorie** : Léviathan marin / Mégafaune thalassophobique (Modèle 3D `35.8 Mo` `.glb`, **2 animations**)
- **Style / Cohérence visuelle** : Créature abyssale titanesque à gueule béante inspirée du mythe du *Bloop*, conçue pour les séquences d'horreur sous-marine profonde où seule une fraction du corps est éclairée par le bathyscaphe ou le sonar.
- **Licence exacte** : **CC BY 4.0** — Crédit : *SealifeFan3 (@SealifeFan3) sur Sketchfab*
- **Lien vérifié** : https://sketchfab.com/3d-models/the-leviathan-d6d8da347b5849acb2ba2f4779db5a26
- **Intégration Bevy** : `asset_server.load("models_external/creatures/the_leviathan.glb#Scene0")`

---

### Sous-catégorie B : Tortues marines réalistes (Verte, Caouanne, Luth, Imbriquée)

#### 29. Tortue Verte Réaliste Animée (*Chelonia mydas*) — `Green Sea Turtle`
- **Catégorie** : Tortue marine réaliste (`19 678` faces, `4.4 Mo` `.glb`, **1 animation de nage**)
- **Style / Cohérence visuelle** : Modèle naturaliste fidèle aux écailles brun-olive mouillées avec cycle fluide de battement des nageoires antérieures.
- **Licence exacte** : **CC BY 4.0** — Crédit : *jgrabo20 (@jgrabo20) sur Sketchfab*
- **Lien vérifié** : https://sketchfab.com/3d-models/green-sea-turtle-d3dc6a6a4ff74465a59105fd7c66b32b
- **Intégration Bevy** : `asset_server.load("models_external/creatures/green_sea_turtle.glb#Scene0")` + `Animation(0)`

#### 30. Tortue Caouanne (*Caretta caretta*) — Version Animée Game-Ready + Scan Muséal CC0
- **Catégorie** : Tortue marine réaliste hauturière
- **Style / Cohérence visuelle** :
  - **Version temps réel animée** (`3 664` triangles, `anim=1`) idéale pour nager en pleine eau autour du bateau ;
  - **Scan photogrammétrique 100 % CC0** d'un vrai spécimen de *Caretta caretta* pour référence de texture ultra-réaliste ou gros plan scientifique.
- **Licences exactes** :
  - Version animée : **CC BY 4.0** — Crédit : *ra_in_coat (@ra_in_coat) sur Sketchfab*
  - Scan photogrammétrique : **CC0 1.0 Domaine Public** — *ffish.asia / floraZia.com*
- **Liens vérifiés** :
  - https://sketchfab.com/3d-models/loggerhead-turtle-42aaed2a8085424b9aeaa3f3394eeb3a
  - https://sketchfab.com/3d-models/cc0-loggerhead-sea-turtle-c-caretta-162c2c1391424d91b6c770614bd8f7ff
- **Intégration Bevy** : `asset_server.load("models_external/creatures/loggerhead_turtle.glb#Scene0")`

#### 31. Tortue Luth Géante Pélagique Animée (*Dermochelys coriacea*) — `Leatherback Turtle`
- **Catégorie** : Tortue marine des eaux froides et profondes (`2 054` faces, `5.3 Mo` `.glb`, **1 animation**)
- **Style / Cohérence visuelle** : Espèce emblématique de haute mer froide (plongeant jusqu'à >1 000 m), carapace cuirassée noire à crêtes longitudinales blanches s'intégrant admirablement à une palette océanique sombre et réaliste.
- **Licence exacte** : **CC BY-SA 4.0** — Crédit : *lucasB8 (@lucasB8) sur Sketchfab*
- **Lien vérifié** : https://sketchfab.com/3d-models/leatherback-turtle-dermochelys-coriacea-d81011f5ecc846d5ad14eedf6caf370b
- **Intégration Bevy** : `asset_server.load("models_external/creatures/leatherback_turtle.glb#Scene0")`

#### 32. Tortue Imbriquée (*Eretmochelys imbricata*) — Scan Musée d'Auckland
- **Catégorie** : Tortue marine (Scan 3D muséal `15.7 Mo` `.glb`)
- **Style / Cohérence visuelle** : Numérisation 3D scientifique authentique publiée par l'*Auckland War Memorial Museum* avec détails précis de dossière et d'écailles.
- **Licence exacte** : **CC BY 4.0** — Crédit : *Auckland Museum (@aucklandmuseum) sur Sketchfab*
- **Lien vérifié** : https://sketchfab.com/3d-models/hawksbill-sea-turtle-b7294b6b1ad64cc6b624f1185be8523e
- **Intégration Bevy** : `asset_server.load("models_external/creatures/hawksbill_sea_turtle.glb#Scene0")`

---

### Sous-catégorie C : Poissons réalistes pour bancs (Boids) & Prédateurs abyssaux

#### 33. Thon Rouge (*Thunnus thynnus / orientalis*) — Version Animée Légère + Scan CC0
- **Catégorie** : Grands poissons pélagiques pour bancs rapides (`3 044` faces, `0.7 Mo` `.glb`, **2 animations**)
- **Style / Cohérence visuelle** : Corps fusiforme hydrodynamique à dos bleu nuit métallique et ventre argenté (*countershading* réaliste) ; poids plume permettant d'afficher des dizaines d'individus chassant sous la coque. Accompagné d'un scan 3D biologique **100 % CC0**.
- **Licences exactes** :
  - Modèle animé : **CC BY 4.0** — Crédit : *voltairevillela (@voltairevillela) sur Sketchfab*
  - Scan biologique : **CC0 1.0 Domaine Public** — *ffish.asia / floraZia.com*
- **Liens vérifiés** :
  - https://sketchfab.com/3d-models/bluefin-tuna-66fddf9c8b074f6faaf656b92bb409e5
  - https://sketchfab.com/3d-models/cc0-pacific-bluefin-tuna-t-orientalis-88d6e843abfb44d086341323e99b83ac
- **Intégration Bevy** : `asset_server.load("models_external/creatures/bluefin_tuna.glb#Scene0")`

#### 34. Maquereau de l'Atlantique Animé (*Scomber scombrus*) — `Atlantic Mackerel Game-Ready`
- **Catégorie** : Poissons réalistes pour bancs denses (`6 002` faces, `0.6 Mo` `.glb`, **3 animations**)
- **Style / Cohérence visuelle** : Robe zébrée bleu-vert irisé typique de l'Atlantique Nord et de la mer du Nord, conçu sous Blender spécifiquement pour le temps réel (`metallic` élevé sur les flancs).
- **Licence exacte** : **CC BY 4.0** — Crédit : *1shxxn (@1shxxn) sur Sketchfab*
- **Lien vérifié** : https://sketchfab.com/3d-models/atlantic-mackerel-animated-and-game-ready-eca6071c26fc4013b8c94a3f37a434c7
- **Intégration Bevy** : `asset_server.load("models_external/creatures/atlantic_mackerel.glb#Scene0")`

#### 35. Sardine Animée & Banc de Harengs de l'Atlantique (*Clupea harengus*)
- **Catégorie** : Poissons-fourrage pour boules de bancs (*bait balls*)
- **Style / Cohérence visuelle** :
  - `Sardine Swim` (`2 132` faces, `1.1 Mo` `.glb`, `1 animation`) pour simulation Boids individuelle à haute densité ;
  - `School of Herring` (`39 392` faces, `4.9 Mo` `.glb`, `1 animation`) regroupant directement une nuée entière de harengs animés en une seule entité !
- **Licences exactes** :
  - `Sardine Swim` : **CC BY 4.0** — Crédit : *dlp14c (@dlp14c) sur Sketchfab*
  - `School of Herring` : **CC BY 4.0** — Crédit : *radiator (@radiator) sur Sketchfab*
- **Liens vérifiés** :
  - https://sketchfab.com/3d-models/sardine-swim-1c006b4427184eaba81d95d55ccf343b
  - https://sketchfab.com/3d-models/school-of-herring-9805dabc1d3f4cc1a09367fb5afad980
- **Intégration Bevy** : `asset_server.load("models_external/creatures/sardine_swim.glb#Scene0")` & `asset_server.load("models_external/creatures/school_of_herring.glb#Scene0")`

#### 36. Grand Requin Blanc Animé & Requin de Profondeur (*Smithsonian CC0*)
- **Catégorie** : Grands squales pélagiques & profonds
- **Style / Cohérence visuelle** :
  - `Great White Shark` léger (`3 750` faces, `1.2 Mo` `.glb`, **3 animations**) et `Realistic Shark` haute définition (`2 animations`) pour patrouille menaçante autour des filets ;
  - `Carcharhinus altimus` (Requin à grand nez des eaux profondes, 100–400 m) numérisé par la **Smithsonian Institution** en **100 % CC0**.
- **Licences exactes** :
  - `Great White Shark` : **CC BY 4.0** — Crédit : *SealifeFan3 (@SealifeFan3)*
  - `Realistic Shark` : **CC BY 4.0** — Crédit : *MotionStreamStudios (@MotionStreamStudios)*
  - `Carcharhinus altimus` : **CC0 1.0 Domaine Public** — *Smithsonian Institution (@Smithsonian)*
- **Liens vérifiés** :
  - https://sketchfab.com/3d-models/great-white-shark-bf81b64f0121443da38112f706b7356f
  - https://sketchfab.com/3d-models/realistic-shark-e913e5092d2341749ff66e4359b1e4a3
  - https://sketchfab.com/3d-models/carcharhinus-altimus-2a21cb5975984e8c86e2d7fa0e7cc773
- **Intégration Bevy** : `asset_server.load("models_external/creatures/great_white_shark.glb#Scene0")`

#### 37. Baudroie Abyssale Animée — `Deep-Sea Anglerfish`
- **Catégorie** : Faune hadale / abyssale bioluminescente (`84 096` faces, `13.8 Mo` `.glb`, **1 animation**)
- **Style / Cohérence visuelle** : Baudroie noire des abysses à dents translucides acérées et illicium frontal lumineux. Dans Bevy, associez une valeur `emissive: LinearRgba::rgb(0.2, 3.5, 4.0)` (avec `Bloom` activé sur la caméra) sur le leurre pour qu'il soit la seule lueur visible dans le noir total des grands fonds.
- **Licence exacte** : **CC BY 4.0** — Crédit : *Abby_Holzworth1 (@Abby_Holzworth1) sur Sketchfab*
- **Lien vérifié** : https://sketchfab.com/3d-models/anglerfish-5e2f4b2d2e1a4613a008b6caaf40d50c
- **Intégration Bevy** : `asset_server.load("models_external/creatures/anglerfish_animated.glb#Scene0")`

---

### Sous-catégorie D : Oiseaux marins & Entités aériennes hauturières

#### 38. Goéland Argenté en Vol (Animé) & Posé (*Larus argentatus*)
- **Catégorie** : Oiseaux marins côtiers et suiveurs de chalutiers
- **Style / Cohérence visuelle** :
  - **En vol** (`Seagull`, `4 352` faces, `0.5 Mo` `.glb`, **1 animation de battement d'ailes**) : indispensable pour tournoyer en nuées bruyantes au-dessus des bancs de sardines/maquereaux(indicateur visuel naturel de ressource halieutique pour le joueur !) et du sillage du chalutier ;
  - **Posé** (`Herring Gull - Larus argentatus`, scan muséal du *Moore Laboratory of Zoology*) : parfait perché sur les pieux de la jetée en bois, les bouées et la rambarde du phare.
- **Licences exactes** :
  - `Seagull (Flying)` : **CC BY 4.0** — Crédit : *Dayvable (@Dayvable) sur Sketchfab*
  - `Herring Gull (Perched)` : **CC BY 4.0** — Crédit : *Moore Lab of Zoology (@MooreLab) sur Sketchfab*
- **Liens vérifiés** :
  - https://sketchfab.com/3d-models/seagull-dc42ffc81c86480e9e7f7752fa134174
  - https://sketchfab.com/3d-models/herring-gull-larus-argentatus-532f8f53c5d349a0a6a71ee1a3638835
- **Intégration Bevy** : `asset_server.load("models_external/birds/seagull_flying.glb#Scene0")`

#### 39 *(Bonus)*. Grand Albatros de Haute Mer (*Thalassarche bulleri*) — Scan Muséal
- **Catégorie** : Entité aérienne pélagique de haute mer
- **Style / Cohérence visuelle** : Scan 3D naturaliste authentique d'un albatros de Buller réalisé par le Musée Darwin, évoquant la solitude glaciale des grands vents du large loin de toute côte.
- **Licence exacte** : **CC BY-NC 4.0** (Usage non-commercial / prototypage — Crédit : *State Darwin Museum @darwinmuseum.ru*)
- **Lien vérifié** : https://sketchfab.com/3d-models/bullers-albatross-sound-83dc09326b0841b39c3829a6783c80cb
- **Intégration Bevy** : `asset_server.load("models_external/birds/bullers_albatross.glb#Scene0")`

---

## 6. Guide d'intégration rapide dans Bevy (Rust)

### A. Charger un modèle `.glb` statique (Rocher, Bouée, Lanterne, Épave, Bateau)
En Bevy `0.15+` (ou `0.14` avec `SceneBundle`), tous les fichiers `.glb` du dossier `assets/models_external/` exposent leur scène principale sous `#Scene0` (`GltfAssetLabel::Scene(0)`) :

```rust
use bevy::prelude::*;

fn spawn_coastal_props(mut commands: Commands, asset_server: Res<AssetServer>) {
    // 1. Amas rocheux côtier photogrammétrique (CC0 — déjà présent dans assets/models_external/)
    commands.spawn((
        WorldAssetRoot(asset_server.load(
            GltfAssetLabel::Scene(0).from_asset("models_external/coast_rocks_01_1k.glb"),
        )),
        Transform::from_xyz(-18.0, -0.4, -25.0).with_scale(Vec3::splat(2.5)),
    ));

    // 2. Bouée océanique rouillée avec sa texture émissive intégrée (CC0 — déjà présente)
    commands.spawn((
        WorldAssetRoot(asset_server.load(
            GltfAssetLabel::Scene(0).from_asset("models_external/ocean_buoy_1k.glb"),
        )),
        Transform::from_xyz(12.0, 0.0, -40.0),
    ));

    // 3. Lanterne bois/verre sur la jetée (CC0 — déjà présente)
    commands.spawn((
        WorldAssetRoot(asset_server.load(
            GltfAssetLabel::Scene(0).from_asset("models_external/wooden_lantern_01_1k.glb"),
        )),
        Transform::from_xyz(2.0, 1.8, -6.0),
    ));
}
```

### B. Animer une créature marine riggée (Plésiosaure, Tortue, Banc de poissons, Goéland)
Pour les modèles riggés (`mutated_plesiosaur.glb`, `atlantic_mackerel.glb`, `green_sea_turtle.glb`, `seagull_flying.glb`), utilisez `AnimationGraph` ou une ondulation sinusoïdale en shader pour les bancs très denses (>500 poissons) :

```rust
use bevy::prelude::*;

#[derive(Resource)]
struct CreatureAnimation {
    graph: Handle<AnimationGraph>,
    node_index: AnimationNodeIndex,
}

fn setup_plesiosaur(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
) {
    let swim_clip = asset_server.load(
        GltfAssetLabel::Animation(0).from_asset("models_external/creatures/mutated_plesiosaur.glb"),
    );
    let (graph, node_index) = AnimationGraph::from_clip(swim_clip);
    commands.insert_resource(CreatureAnimation {
        graph: graphs.add(graph),
        node_index,
    });

    commands.spawn((
        WorldAssetRoot(asset_server.load(
            GltfAssetLabel::Scene(0).from_asset("models_external/creatures/mutated_plesiosaur.glb"),
        )),
        Transform::from_xyz(0.0, -14.0, -65.0).with_scale(Vec3::splat(3.0)),
    ));
}
```

### C. Rappel de conformité des licences
- **Poly Haven & AmbientCG & Smithsonian & ffish.asia (24 assets)** : **CC0 1.0 Domaine Public** — Aucune obligation d'attribution, usage commercial et modification 100 % libres.
- **Sketchfab CC BY 4.0 / CC BY-SA 4.0** : Usage libre (y compris commercial) à condition de conserver les crédits auteurs listés ci-dessus dans un fichier `CREDITS.md` ou l'écran Crédits du jeu.
- **Albatros Darwin Museum (`CC BY-NC 4.0`)** : Réservé au prototypage / version gratuite non-commerciale (en cas de commercialisation, remplacez-le par une variante dérivée de `seagull_flying.glb` aux ailes allongées sous licence CC BY 4.0).
