"""Validate ModelRadar static catalog schemas, integrity and domain rules."""

from __future__ import annotations

import hashlib
import json
import sys
from pathlib import Path
from typing import Any

from jsonschema import Draft202012Validator
from referencing import Registry, Resource

ROOT = Path(__file__).resolve().parents[1]
CATALOG = ROOT / "catalog"
SCHEMA_DIR = CATALOG / "schema"
FIXTURE_DIR = CATALOG / "fixtures"

DATA_FILES = {
    "providers.json": "providers.schema.json",
    "models.json": "models.schema.json",
    "access-options.json": "access-options.schema.json",
    "evidence.json": "evidence.schema.json",
    "changelog.json": "changelog.schema.json",
}
MAX_FILE_BYTES = 5 * 1024 * 1024
SUPPORTED_SCHEMA_VERSION = "1.0.0"


class ValidationFailure(Exception):
    pass


def load_registry() -> Registry:
    registry = Registry()
    for path in sorted(SCHEMA_DIR.glob("*.json")):
        resource = Resource.from_contents(json.loads(path.read_text(encoding="utf-8")))
        registry = registry.with_resource(path.name, resource)
    return registry


def check_schema(instance: Any, schema_name: str, registry: Registry, label: str) -> None:
    schema = json.loads((SCHEMA_DIR / schema_name).read_text(encoding="utf-8"))
    validator = Draft202012Validator(schema, registry=registry)
    errors = sorted(validator.iter_errors(instance), key=lambda error: list(error.path))
    for error in errors:
        location = "/".join(str(part) for part in error.absolute_path)
        raise ValidationFailure(f"{label}[{location}]: {error.message}")


def unique_ids(items: list[dict[str, Any]], key: str, label: str) -> set[str]:
    seen: set[str] = set()
    for item in items:
        value = item[key]
        if value in seen:
            raise ValidationFailure(f"{label}: duplicate {key} '{value}'")
        seen.add(value)
    return seen


def check_business_rules(data: dict[str, list[dict[str, Any]]]) -> None:
    providers = {p["provider_id"] for p in data["providers.json"]}
    models = {m["model_id"] for m in data["models.json"]}
    evidence = {e["evidence_id"]: e for e in data["evidence.json"]}
    unique_ids(data["evidence.json"], "evidence_id", "evidence.json")
    unique_ids(data["access-options.json"], "access_option_id", "access-options.json")

    for model in data["models.json"]:
        if model["provider_id"] not in providers:
            raise ValidationFailure(
                f"models.json: '{model['model_id']}' references unknown provider '{model['provider_id']}'"
            )

    for record in evidence.values():
        subject_type = record["subject_type"]
        collection = {
            "provider": providers,
            "model": models,
            "access_option": {o["access_option_id"] for o in data["access-options.json"]},
        }[subject_type]
        if record["subject_id"] not in collection:
            raise ValidationFailure(
                f"evidence.json: '{record['evidence_id']}' references unknown {subject_type} '{record['subject_id']}'"
            )

    for option in data["access-options.json"]:
        oid = option["access_option_id"]
        if option["model_id"] not in models:
            raise ValidationFailure(f"{oid}: unknown model '{option['model_id']}'")
        if option["provider_id"] not in providers:
            raise ValidationFailure(f"{oid}: unknown provider '{option['provider_id']}'")
        if option["free_type"] == "free_web_only" and option["access_type"] == "api":
            raise ValidationFailure(f"{oid}: free_web_only cannot be used with access_type=api")
        if option["api_protocol"] is not None and option["access_type"] != "api":
            raise ValidationFailure(f"{oid}: api_protocol requires access_type=api")
        if option["api_protocol"] is not None and option["base_url"] is None:
            raise ValidationFailure(f"{oid}: api_protocol requires a public official base_url")
        quota = option["quota"]
        if quota is not None:
            for field in ("requests", "tokens", "rpm", "tpm"):
                if quota[field] is not None and quota[field] <= 0:
                    raise ValidationFailure(f"{oid}: quota.{field} must use null for unknown, never 0")
        linked = []
        for eid in option["evidence_ids"]:
            record = evidence.get(eid)
            if record is None:
                raise ValidationFailure(f"{oid}: unknown evidence '{eid}'")
            allowed_subjects = {
                ("access_option", oid),
                ("provider", option["provider_id"]),
                ("model", option["model_id"]),
            }
            if (record["subject_type"], record["subject_id"]) not in allowed_subjects:
                raise ValidationFailure(f"{oid}: evidence '{eid}' is not about this option, its provider or model")
            linked.append(record)
        if option["verification_status"] == "verified":
            if option["last_verified_at"] is None:
                raise ValidationFailure(f"{oid}: verified status requires last_verified_at")
            if not any(
                record["evidence_status"] == "verified"
                and record["checked_at"] is not None
                and record["subject_type"] == "access_option"
                and record["subject_id"] == oid
                for record in linked
            ):
                raise ValidationFailure(f"{oid}: verified status requires direct verified evidence with checked_at")


def validate_manifest(manifest: dict[str, Any], registry: Registry) -> None:
    check_schema(manifest, "manifest.schema.json", registry, "manifest.json")
    if manifest["schema_version"] != SUPPORTED_SCHEMA_VERSION:
        raise ValidationFailure(
            f"Unsupported schema_version {manifest['schema_version']}; expected {SUPPORTED_SCHEMA_VERSION}"
        )
    listed = [entry["path"] for entry in manifest["files"]]
    if len(listed) != len(set(listed)):
        raise ValidationFailure("manifest.json: duplicate file entries")
    if set(listed) != set(DATA_FILES):
        raise ValidationFailure(f"manifest.json: expected files {sorted(DATA_FILES)}, got {sorted(listed)}")
    for entry in manifest["files"]:
        path = CATALOG / entry["path"]
        if not path.is_file() or not path.resolve().is_relative_to(CATALOG):
            raise ValidationFailure(f"manifest.json: missing or unsafe path '{entry['path']}'")
        data = path.read_bytes()
        if not data or len(data) > MAX_FILE_BYTES:
            raise ValidationFailure(f"manifest.json: invalid size for '{entry['path']}'")
        if len(data) != entry["size_bytes"]:
            raise ValidationFailure(f"manifest.json: size mismatch for '{entry['path']}'")
        if hashlib.sha256(data).hexdigest() != entry["sha256"]:
            raise ValidationFailure(f"manifest.json: SHA-256 mismatch for '{entry['path']}'")


def load_catalog(directory: Path) -> dict[str, list[dict[str, Any]]]:
    data: dict[str, list[dict[str, Any]]] = {}
    for name in DATA_FILES:
        path = directory / name
        if not path.is_file():
            raise ValidationFailure(f"Missing catalog file: {name}")
        data[name] = json.loads(path.read_text(encoding="utf-8"))
    return data


def validate_fixtures(registry: Registry) -> int:
    if not FIXTURE_DIR.is_dir():
        return 0
    context = load_catalog(CATALOG)
    count = 0
    for path in sorted(FIXTURE_DIR.glob("*.json")):
        payload = json.loads(path.read_text(encoding="utf-8"))
        options = payload["access-options"] if isinstance(payload, dict) else payload
        expect_valid = path.name.startswith("valid_")
        try:
            test_data = {**context, "access-options.json": context["access-options.json"] + options}
            check_schema(options, "access-options.schema.json", registry, path.name)
            check_business_rules(test_data)
            valid = True
            detail = ""
        except ValidationFailure as error:
            valid = False
            detail = str(error)
        if valid != expect_valid:
            raise ValidationFailure(
                f"Fixture {path.name} expected {'valid' if expect_valid else 'invalid'} but got "
                f"{'valid' if valid else 'invalid'}: {detail}"
            )
        count += 1
    return count


def main() -> None:
    registry = load_registry()
    manifest_path = CATALOG / "manifest.json"
    if not manifest_path.is_file():
        raise ValidationFailure("Missing catalog/manifest.json; run scripts/build_catalog_manifest.py")
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    validate_manifest(manifest, registry)

    data = load_catalog(CATALOG)
    for name, schema_name in DATA_FILES.items():
        check_schema(data[name], schema_name, registry, name)
    check_business_rules(data)
    fixtures = validate_fixtures(registry)
    print(
        f"Catalog validation passed: version {manifest['catalog_version']}, "
        f"{len(data['providers.json'])} providers, {len(data['models.json'])} models, "
        f"{len(data['access-options.json'])} access options, {len(data['evidence.json'])} evidence records, "
        f"{fixtures} fixtures."
    )


if __name__ == "__main__":
    try:
        main()
    except ValidationFailure as error:
        print(f"ERROR: {error}", file=sys.stderr)
        raise SystemExit(1) from None
