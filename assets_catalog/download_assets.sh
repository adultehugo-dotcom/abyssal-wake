#!/usr/bin/env bash
# ==============================================================================
# Abyssal Wake — Script automatique de téléchargement d'assets 3D & PBR (2K/4K)
# ==============================================================================
# Télécharge depuis l'API officielle Poly Haven (100 % CC0) et AmbientCG (CC0)
# les modèles 3D photogrammétriques (.gltf + conversion automatique en .glb
# binaire autonome prêt pour Bevy) ainsi que les textures PBR haute résolution.
#
# Supporte également le téléchargement automatique des créatures marines et
# navires Sketchfab (CC0 / CC-BY) si la variable SKETCHFAB_API_TOKEN est définie.
#
# Exemples d'utilisation :
#   ./download_assets.sh                       # Pack complet CC0 en 2K (recommandé PC)
#   ./download_assets.sh --res 4k              # Pack complet CC0 en 4K (Ultra HD)
#   ./download_assets.sh --res 1k --pack basic # Pack léger 1K (déjà pré-installé)
#   ./download_assets.sh --dry-run             # Affiche les fichiers sans télécharger
#   SKETCHFAB_API_TOKEN=xxx ./download_assets.sh --with-sketchfab
# ==============================================================================

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PROJECT_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
DEST_DIR="${PROJECT_ROOT}/assets/models_external"

RES="2k"
PACK="full"
DRY_RUN="0"
WITH_SKETCHFAB="0"

usage() {
    cat <<EOF
Usage: $(basename "$0") [OPTIONS]

Options:
  --res <1k|2k|4k>     Résolution des textures et modèles Poly Haven (défaut: 2k)
  --pack <basic|full|models|textures>
                       Sélection du lot CC0 à télécharger (défaut: full)
                         - basic    : 6 modèles essentiels + 2 matériaux côtiers
                         - models   : 14 modèles 3D côtiers, îlot & exploitation marine
                         - textures : 5 matériaux PBR sols marins/côtes + cordage CC0
                         - full     : Tous les modèles 3D + tous les matériaux PBR CC0
  --with-sketchfab     Télécharge aussi les entités marines Sketchfab (.glb)
                       (nécessite export SKETCHFAB_API_TOKEN="votre_token_gratuit")
  --dry-run            Vérifie les URLs auprès de l'API sans écrire sur le disque
  -h, --help           Affiche cette aide
EOF
}

while [[ $# -gt 0 ]]; do
    case "$1" in
        --res)
            RES="${2:-2k}"
            shift 2
            ;;
        --pack)
            PACK="${2:-full}"
            shift 2
            ;;
        --with-sketchfab)
            WITH_SKETCHFAB="1"
            shift
            ;;
        --dry-run)
            DRY_RUN="1"
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            echo "Option inconnue : $1" >&2
            usage
            exit 1
            ;;
    esac
done

if [[ ! "$RES" =~ ^(1k|2k|4k)$ ]]; then
    echo "Erreur : --res doit être 1k, 2k ou 4k (reçu : $RES)" >&2
    exit 1
fi

if [[ ! "$PACK" =~ ^(basic|full|models|textures)$ ]]; then
    echo "Erreur : --pack doit être basic, full, models ou textures (reçu : $PACK)" >&2
    exit 1
fi

mkdir -p "$DEST_DIR"

echo "=================================================================="
echo " Abyssal Wake — Pipeline Assets 3D Externes"
echo " Destination : ${DEST_DIR}"
echo " Résolution  : ${RES} | Pack : ${PACK} | Dry-run : ${DRY_RUN}"
echo "=================================================================="

export AW_DEST_DIR="$DEST_DIR"
export AW_RES="$RES"
export AW_PACK="$PACK"
export AW_DRY_RUN="$DRY_RUN"
export AW_WITH_SKETCHFAB="$WITH_SKETCHFAB"

python3 -u - <<'PYEOF'
import copy
import json
import os
import struct
import sys
import urllib.request
import zipfile
import io

DEST_DIR = os.environ["AW_DEST_DIR"]
RES = os.environ["AW_RES"]
PACK = os.environ["AW_PACK"]
DRY_RUN = os.environ["AW_DRY_RUN"] == "1"
WITH_SKETCHFAB = os.environ["AW_WITH_SKETCHFAB"] == "1"
SF_TOKEN = os.environ.get("SKETCHFAB_API_TOKEN", "").strip()

UA = {"User-Agent": "AbyssalWakeAssetPipeline/1.0"}

BASIC_MODELS = [
    "coast_rocks_01",
    "namaqualand_boulder_02",
    "ocean_buoy",
    "barrel_03",
    "wooden_lantern_01",
    "wooden_crate_01",
]

EXTRA_MODELS = [
    "coastal_cliff_01",
    "coast_line_01",
    "modular_wooden_pier",
    "ship_pinnace",
    "portable_searchlight",
    "industrial_caged_sconce",
    "lifebuoy",
    "metal_jerrycan",
]

BASIC_TEXTURES = [
    "coast_land_rocks_01",
    "damp_beach_sand",
]

EXTRA_TEXTURES = [
    "coast_sand_rocks_02",
    "floor_pebbles_01",
    "weathered_planks",
]

SKETCHFAB_ASSETS = [
    # (sous-dossier, nom_fichier_cible, uid_sketchfab, titre)
    ("creatures", "mutated_plesiosaur.glb", "5232584132d24bac9c9bdf729f38ba06", "Mutated Plesiosaur (Animated, CC-BY)"),
    ("creatures", "elasmosaurus.glb", "f26ddab0971943f8bdc5ab21873c47f5", "Dinoraul's Elasmosaurus (CC-BY)"),
    ("creatures", "plesiosaurus.glb", "ec40bd093ace425fa80bf1e012e180cb", "Plesiosaurus dolichodeirus (CC-BY)"),
    ("creatures", "mosasaurus_animated.glb", "684754a2ad8c46aca0634326b53d1f04", "Mosasaurus Animated (CC-BY)"),
    ("creatures", "the_leviathan.glb", "d6d8da347b5849acb2ba2f4779db5a26", "The Leviathan Animated (CC-BY)"),
    ("creatures", "green_sea_turtle.glb", "d3dc6a6a4ff74465a59105fd7c66b32b", "Green Sea Turtle Animated (CC-BY)"),
    ("creatures", "loggerhead_turtle.glb", "42aaed2a8085424b9aeaa3f3394eeb3a", "Loggerhead Turtle Animated (CC-BY)"),
    ("creatures", "leatherback_turtle.glb", "d81011f5ecc846d5ad14eedf6caf370b", "Leatherback Turtle Animated (CC-BY-SA)"),
    ("creatures", "bluefin_tuna.glb", "66fddf9c8b074f6faaf656b92bb409e5", "Bluefin Tuna Animated (CC-BY)"),
    ("creatures", "atlantic_mackerel.glb", "eca6071c26fc4013b8c94a3f37a434c7", "Atlantic Mackerel Animated (CC-BY)"),
    ("creatures", "sardine_swim.glb", "1c006b4427184eaba81d95d55ccf343b", "Sardine Swim Animated (CC-BY)"),
    ("creatures", "school_of_herring.glb", "9805dabc1d3f4cc1a09367fb5afad980", "School of Herring Animated (CC-BY)"),
    ("creatures", "great_white_shark.glb", "bf81b64f0121443da38112f706b7356f", "Great White Shark Animated (CC-BY)"),
    ("creatures", "carcharhinus_altimus_cc0.glb", "2a21cb5975984e8c86e2d7fa0e7cc773", "Smithsonian Bignose Shark (CC0)"),
    ("creatures", "anglerfish_animated.glb", "5e2f4b2d2e1a4613a008b6caaf40d50c", "Deep-Sea Anglerfish Animated (CC-BY)"),
    ("birds", "seagull_flying.glb", "dc42ffc81c86480e9e7f7752fa134174", "Flying Seagull Animated (CC-BY)"),
    ("birds", "herring_gull_perched.glb", "532f8f53c5d349a0a6a71ee1a3638835", "Herring Gull Scan (CC-BY)"),
    ("vessels", "small_fishing_trawler.glb", "e3175ce6f47d47f6ac3dfd7fc5122789", "Small Fishing Trawler (CC-BY)"),
    ("vessels", "old_fishing_boat_scan.glb", "5038686b3c074ebba576b85f0bb48970", "Old Fishing Boat Lochinver Scan (CC-BY)"),
    ("vessels", "shipwreck_bretagne.glb", "2b9a400cbfa842f4a050d7f7021666c0", "Shipwreck in Bretagne (CC-BY)"),
    ("vessels", "san_pedro_shipwreck_noaa.glb", "386cceee80664a6ebc16eb1ea717d3b9", "NOAA San Pedro Shipwreck (CC-BY)"),
    ("props", "coiled_rope.glb", "f771d9bbc8384f44aeb63f100b3a16a4", "Coiled Maritime Rope (CC-BY)"),
    ("props", "ship_windlass_winch.glb", "c16e5ae35a0249b882f9c18904cd40a6", "Ship Windlass Winch (CC-BY)"),
    ("props", "hall_anchor.glb", "2d365a25c01d47c099860274d149cd85", "Stockless Hall Anchor (CC-BY)"),
]


def fetch_json(url, headers=None):
    hdrs = dict(UA)
    if headers:
        hdrs.update(headers)
    req = urllib.request.Request(url, headers=hdrs)
    with urllib.request.urlopen(req, timeout=30) as resp:
        return json.loads(resp.read().decode("utf-8"))


def download_file(url, dest):
    if DRY_RUN:
        print(f"  [DRY-RUN] {url} -> {dest}")
        return
    os.makedirs(os.path.dirname(dest), exist_ok=True)
    req = urllib.request.Request(url, headers=UA)
    with urllib.request.urlopen(req, timeout=120) as resp, open(dest, "wb") as out:
        while True:
            chunk = resp.read(262144)
            if not chunk:
                break
            out.write(chunk)


def gltf_to_glb(gltf_path, glb_path):
    """Assemble un fichier .gltf + .bin + images externes en un .glb binaire glTF 2.0 autonome."""
    base = os.path.dirname(gltf_path)
    with open(gltf_path, "r", encoding="utf-8") as f:
        gltf = copy.deepcopy(json.load(f))

    bin_data = bytearray()
    for buf in gltf.get("buffers", []):
        uri = buf.get("uri")
        if uri:
            with open(os.path.join(base, uri), "rb") as bf:
                bin_data.extend(bf.read())
            while len(bin_data) % 4 != 0:
                bin_data.append(0)
            del buf["uri"]

    buffer_views = gltf.setdefault("bufferViews", [])
    for img in gltf.get("images", []):
        uri = img.get("uri")
        if uri:
            img_path = os.path.join(base, uri)
            with open(img_path, "rb") as imf:
                img_bytes = imf.read()
            offset = len(bin_data)
            length = len(img_bytes)
            bin_data.extend(img_bytes)
            while len(bin_data) % 4 != 0:
                bin_data.append(0)
            bv_idx = len(buffer_views)
            buffer_views.append({"buffer": 0, "byteOffset": offset, "byteLength": length})
            ext = os.path.splitext(uri)[1].lower()
            img.pop("uri", None)
            img["bufferView"] = bv_idx
            img["mimeType"] = "image/png" if ext == ".png" else "image/jpeg"

    if gltf.get("buffers"):
        gltf["buffers"][0]["byteLength"] = len(bin_data)
    else:
        gltf["buffers"] = [{"byteLength": len(bin_data)}]

    json_bytes = json.dumps(gltf, separators=(",", ":")).encode("utf-8")
    while len(json_bytes) % 4 != 0:
        json_bytes += b" "

    total_len = 12 + 8 + len(json_bytes) + 8 + len(bin_data)
    with open(glb_path, "wb") as out:
        out.write(struct.pack("<III", 0x46546C67, 2, total_len))
        out.write(struct.pack("<II", len(json_bytes), 0x4E4F534A))
        out.write(json_bytes)
        out.write(struct.pack("<II", len(bin_data), 0x004E4942))
        out.write(bin_data)


models = []
textures = []
if PACK == "basic":
    models = BASIC_MODELS
    textures = BASIC_TEXTURES
elif PACK == "models":
    models = BASIC_MODELS + EXTRA_MODELS
elif PACK == "textures":
    textures = BASIC_TEXTURES + EXTRA_TEXTURES
elif PACK == "full":
    models = BASIC_MODELS + EXTRA_MODELS
    textures = BASIC_TEXTURES + EXTRA_TEXTURES

if models:
    print(f"\n--- Téléchargement de {len(models)} modèles 3D Poly Haven CC0 ({RES}) ---")
for aid in models:
    meta = fetch_json(f"https://api.polyhaven.com/files/{aid}")
    gltf_res = meta.get("gltf", {})
    chosen_res = RES if RES in gltf_res else ("2k" if "2k" in gltf_res else list(gltf_res.keys())[0])
    info = gltf_res[chosen_res]["gltf"]
    model_dir = os.path.join(DEST_DIR, aid)
    gltf_file = os.path.join(model_dir, f"{aid}_{chosen_res}.gltf")
    glb_file = os.path.join(DEST_DIR, f"{aid}_{chosen_res}.glb")
    print(f"[CC0 Model] {aid} ({chosen_res})")
    download_file(info["url"], gltf_file)
    for rel_path, inc_info in info.get("include", {}).items():
        download_file(inc_info["url"], os.path.join(model_dir, rel_path))
    if not DRY_RUN:
        gltf_to_glb(gltf_file, glb_file)
        size_mb = os.path.getsize(glb_file) / 1048576
        print(f"  -> Binaire Bevy prêt : {glb_file} ({size_mb:.2f} Mo)")

if textures:
    print(f"\n--- Téléchargement de {len(textures)} matériaux PBR Poly Haven CC0 ({RES}) ---")
for tid in textures:
    meta = fetch_json(f"https://api.polyhaven.com/files/{tid}")
    tdir = os.path.join(DEST_DIR, f"textures_{RES}", tid)
    print(f"[CC0 PBR] {tid} ({RES})")
    for map_key in ["Diffuse", "nor_gl", "arm", "Rough", "Displacement"]:
        if map_key in meta and RES in meta[map_key]:
            fmt_dict = meta[map_key][RES]
            fmt = "jpg" if "jpg" in fmt_dict else list(fmt_dict.keys())[0]
            url = fmt_dict[fmt]["url"]
            download_file(url, os.path.join(tdir, os.path.basename(url)))

    # Télécharge également la texture de cordage CC0 Rope001 depuis AmbientCG si pack full/textures
if PACK in ("full", "textures"):
    print(f"\n--- Matériau PBR Cordage Marin CC0 (AmbientCG Rope001) ---")
    acg_res = "2K" if RES in ("1k", "2k") else "4K"
    acg_url = f"https://ambientcg.com/get?file=Rope001_{acg_res}-JPG.zip"
    rope_dir = os.path.join(DEST_DIR, f"textures_{RES}", "rope_001_cc0")
    if DRY_RUN:
        print(f"  [DRY-RUN] {acg_url} -> {rope_dir}/")
    else:
        os.makedirs(rope_dir, exist_ok=True)
        req = urllib.request.Request(acg_url, headers={"User-Agent": "Mozilla/5.0"})
        with urllib.request.urlopen(req, timeout=120) as resp:
            zbytes = resp.read()
        with zipfile.ZipFile(io.BytesIO(zbytes)) as zf:
            zf.extractall(rope_dir)
        print(f"  -> Extrait dans : {rope_dir}")

if WITH_SKETCHFAB:
    print("\n--- Téléchargement des entités marines Sketchfab (.glb) ---")
    if not SF_TOKEN:
        print("  [!] Variable SKETCHFAB_API_TOKEN absente.")
        print("      Créez un token gratuit sur https://sketchfab.com/settings/password")
        print("      puis relancez : SKETCHFAB_API_TOKEN=votre_token ./download_assets.sh --with-sketchfab")
        sys.exit(1)
    for subdir, filename, uid, title in SKETCHFAB_ASSETS:
        target = os.path.join(DEST_DIR, subdir, filename)
        print(f"[Sketchfab] {title} ({uid})")
        if DRY_RUN:
            print(f"  [DRY-RUN] https://api.sketchfab.com/v3/models/{uid}/download -> {target}")
            continue
        try:
            dl_info = fetch_json(
                f"https://api.sketchfab.com/v3/models/{uid}/download",
                headers={"Authorization": f"Token {SF_TOKEN}"},
            )
            glb_url = (dl_info.get("glb") or {}).get("url")
            if glb_url:
                download_file(glb_url, target)
                print(f"  -> Sauvegardé : {target}")
            else:
                print(f"  [!] Pas d'archive .glb directe pour {uid}, vérifiez https://sketchfab.com/models/{uid}")
        except Exception as exc:
            print(f"  [!] Échec sur {uid} ({title}): {exc}")

print("\nTerminé avec succès ! Vos assets sont prêts pour Bevy dans :")
print(f"  {DEST_DIR}")
PYEOF
