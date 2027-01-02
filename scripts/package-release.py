"""Genera los metadatos y las sumas SHA-256 de una entrega de SOLES.

Uso, después de compilar el APK, el escritorio y el hub:
    python scripts/package-release.py

Lee la versión de Cargo.toml y los tres binarios de artifacts/. No descarga
nada ni habla con GitHub; publicar los archivos sigue siendo un paso separado.
"""

from __future__ import annotations

import hashlib
import json
import re
import sys
from pathlib import Path


ROOT = Path(__file__).resolve().parent.parent
ARTIFACTS = ROOT / "artifacts"
REPOSITORY = "https://github.com/eddydktslorp/SOLES"


def main() -> int:
    workspace = (ROOT / "Cargo.toml").read_text(encoding="utf-8")
    version_match = re.search(r'(?m)^version\s*=\s*"([^"]+)"', workspace)
    if not version_match:
        print("No se encontró version en Cargo.toml.", file=sys.stderr)
        return 1
    version = version_match.group(1)
    tag = f"v{version}"

    files = [
        ("windows-x64", f"SOLES-{version}-windows-x64.exe"),
        ("android", f"SOLES-{version}-android-debug.apk"),
        ("hub-windows-x64", f"soles-hub-{version}-windows-x64.exe"),
    ]
    assets = []
    sums = []
    for platform, name in files:
        path = ARTIFACTS / name
        if not path.is_file():
            print(f"Falta artifacts/{name}. Compila antes de empaquetar.", file=sys.stderr)
            return 1
        sha256 = hashlib.sha256(path.read_bytes()).hexdigest()
        assets.append(
            {
                "platform": platform,
                "name": name,
                "url": f"{REPOSITORY}/releases/download/{tag}/{name}",
                "size": path.stat().st_size,
                "sha256": sha256,
            }
        )
        sums.append(f"{sha256}  {name}")

    metadata = {
        "schema": 1,
        "version": version,
        "release": f"{REPOSITORY}/releases/tag/{tag}",
        "assets": assets,
    }
    # newline final y UTF-8 sin BOM: los actualizadores leen este JSON directo.
    (ARTIFACTS / "updates.json").write_text(
        json.dumps(metadata, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    (ARTIFACTS / "SHA256SUMS.txt").write_text("\n".join(sums) + "\n", encoding="utf-8")
    for asset in assets:
        print(f"{asset['sha256']}  {asset['size']:>9}  {asset['name']}")
    print("Generados artifacts/updates.json y artifacts/SHA256SUMS.txt para", tag)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
