"""Generate catalog/manifest.json with real SHA-256 digests and byte sizes."""

from __future__ import annotations

import argparse
import hashlib
import json
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CATALOG = ROOT / "catalog"
ALLOWED_FILES = (
    "providers.json",
    "models.json",
    "access-options.json",
    "evidence.json",
    "changelog.json",
)
MAX_FILE_BYTES = 5 * 1024 * 1024
SCHEMA_VERSION = "1.0.0"


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--catalog-version", type=int, required=True)
    parser.add_argument("--generated-at", default=datetime.now(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"))
    args = parser.parse_args()
    if args.catalog_version < 1:
        raise SystemExit("catalog_version must be >= 1")

    files = []
    for name in ALLOWED_FILES:
        path = CATALOG / name
        data = path.read_bytes()
        if not data or len(data) > MAX_FILE_BYTES:
            raise SystemExit(f"Invalid size for {name}: {len(data)} bytes")
        files.append(
            {
                "path": name,
                "sha256": hashlib.sha256(data).hexdigest(),
                "size_bytes": len(data),
            }
        )

    manifest = {
        "catalog_version": args.catalog_version,
        "schema_version": SCHEMA_VERSION,
        "generated_at": args.generated_at,
        "files": files,
    }
    (CATALOG / "manifest.json").write_text(
        json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    print(f"Wrote catalog/manifest.json for catalog_version {args.catalog_version}")


if __name__ == "__main__":
    main()
