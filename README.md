# ABYSSAL WAKE — Exploration & Exploitation Marine Réaliste (`Bevy 0.20` + `Rust` + `Rapier3D`)

Jeu d'exploration et d'exploitation marine réaliste à atmosphère thalassophobique, conçu en **Rust** avec **Bevy 0.20 (`Vulkan / DirectX 12 / Metal / WebGL2`)** et **Rapier3D SIMD**.

## Points Clés de l'Architecture

1. **Shaders d'Océan & Météo Dynamique (`assets/shaders/ocean.wesl`, `src/ocean.rs`, `src/wave_field.rs`)**
   - Maillage concentrique adaptatif (*Clipmap polaire*) centré sur la caméra (triangles denses de `0.6 m` autour du bateau jusqu'à `860 m` d'horizon en **un seul Draw Call**).
   - **6 ondes directionnelles de Gerstner** synchronisées mathématiquement à 100 % entre le Vertex Shader GPU et le moteur physique CPU (`Rapier3D`).
   - **Optique marine** : réflectance de Fresnel, *Subsurface Scattering* (translucidité bleu-émeraude à travers les crêtes fines), écume de déferlement Jacobienne, sillage en V du chalutier, ressac côtier autour de l'île.
   - **Événements météorologiques continus** : brume épaisse (`ExponentialSquared`), houle ventée, tempête océanique violente, pluie oblique poussée par le vecteur vent réel, éclairs fourchus et tonnerre différé selon la vitesse du son.

2. **Navigation Physique & Exploitation Marine (`src/physics.rs`, `src/ship.rs`)**
   - **Flottabilité multi-points à 12 capteurs hydrostatiques** sous la coque du chalutier *Nautilus IV* (`18,5 tonnes`), dérive au vent réel sur la superstructure, grip latéral de quille, couple de gouvernail proportionnel au flux d'eau.
   - **Boucle d'exploitation mixte** :
     - **Treuil abyssal (`[F]` / `[Z]` / `[X]`)** : descente d'une nasse/sonde lourde jusqu'à `-125 m` dans la Fosse Abyssale avec tension physique sur la poupe.
     - **Chalut pélagique (`[T]`)** : pêche active dans les bancs de poissons repérés au sonar et aux oiseaux marins.
     - **Île Rocheuse du Phare & Ponton d'Accostage (`[B]` / `[U]`)** : accostage, vente des prises, réparation de coque et **exploration libre à pied sur terre ferme** jusqu'au sommet du phare tournant.

3. **Moteur d'Animation Physique Hybride à 3 Couches (`src/animation.rs`)**
   - **Rigs + Cinématique Inverse Analytique (`Two-Bone IK`)** : les genoux du marin fléchissent dynamiquement sur le pont qui tangue et ses mains suivent les rayons de la barre ; nageoires hydrodynamiques en « 8 » pour les tortues marines.
   - **`Inertialization` ($C^1$ position + vitesse)** : transitions instantanées par ressort critique amorti — **aucune coupure d'animation ni attente de fin de boucle**.
   - **`Active Ragdoll` (Contrôleurs musculaires PD + Propagation des Forces)** : lors d'un impact de vague scélérate, d'un talonnage rocheux ou d'un choc (`[K]` pour tester à tout moment en plein mouvement), la force externe s'additionne à l'élan actuel du corps et projette les bras vers le haut par réflexe d'équilibre avant récupération musculaire progressive.
   - **Chaîne Vertébrale Multi-Segments (`28 segments`)** : propagation d'onde biomécanique et émergence hors de l'eau du long cou du **Léviathan / Créature type Loch Ness**.

4. **Assets Procéduraux + Catalogue de 38 Assets 3D Réalistes & Audio Réel d'Internet**
   - **Zéro image générée par IA, zéro musique générée** : démarrage 100 % procédural codé mathématiquement + touche **`[F8]`** pour charger à chaud les premiers assets photogrammétriques **CC0** déjà présents dans `assets/models_external/`.
   - Catalogue complet vérifié dans [`assets_catalog/CATALOGUE_ASSETS_3D.md`](assets_catalog/CATALOGUE_ASSETS_3D.md) + script automatique [`assets_catalog/download_assets.sh`](assets_catalog/download_assets.sh).
   - 12 enregistrements sonores réels libres de droits (Wikimedia Commons, archives USC/Internet Archive, hydrophone abyssal **NOAA PMEL**) spatialisés en 3D et documentés dans [`assets/audio/AUDIO_SOURCES.md`](assets/audio/AUDIO_SOURCES.md).

---

## Lancer en Natif sur PC (Performance Maximale `Vulkan / DX12 / Metal`, sans limite RAM)

```bash
# Compiler et lancer en mode Release ultra-optimisé (SIMD + ThinLTO)
cargo run --release
```

### Télécharger les packs d'assets 3D réalistes haute définition (2K / 4K)

```bash
./assets_catalog/download_assets.sh --res 2k --pack full
```

---

## Commandes en Jeu

| Touche | Action |
| :--- | :--- |
| **`Z / S`** *(ou `W / S`, `Haut / Bas`)* | Régime moteur avant/arrière (à la barre) ou Marche avant/arrière (à pied) |
| **`Q / D`** *(ou `A / D`, `Gauche / Droite`)* | Gouvernail bâbord/tribord (à la barre) ou Rotation (à pied) |
| **`Shift`** | Courir (sur le pont ou sur l'Île du Phare) |
| **`Espace`** | Stop machines d'urgence & remise à zéro de la barre |
| **`Clic Gauche/Droit + Souris` / `Molette`** | Orienter la caméra & Zoomer (en 3ème personne) |
| **`V`** ou **`C`** | Basculer **Vue 1ère Personne** <-> **Vue 3ème Personne** |
| **`E`** | Lâcher / Reprendre la barre (passer en marche libre sur le pont) |
| **`B`** | **Débarquer sur le ponton / l'Île du Phare** ou remonter à bord |
| **`F`** *(et `Z / X`)* | Descendre / Remonter le **Treuil de prélèvement abyssal** |
| **`T`** | Déployer / Relever le **Chalut de pêche pélagique** |
| **`U`** | Décharger la cargaison & réparer la coque (près du ponton du Phare) |
| **`L`** *(et `[` / `]`)* | Allumer / Éteindre et orienter le projecteur de proue |
| **`R`** / **`G`** | Ping Sonar actif / Corne de brume (repousse le Léviathan proche) |
| **`K`** | Simuler un **choc physique directionnel** sur le marin en mouvement (test Active Ragdoll) |
| **`F1` / `F2` / `F3` / `F4` / `F5`** | Brume calme / Houle / Tempête violente / Grain abyssal / Cycle auto |
| **`F6`** / **`F7`** | Approcher les entités aériennes d'orage / Déclencher l'émergence du **Léviathan** |
| **`F8`** | Activer/Désactiver les props 3D photogrammétriques externes CC0 |
| **`M`** / **`H`** | Couper le son / Afficher-Masquer l'aide des commandes |
