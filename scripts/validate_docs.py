from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
REQUIRED_README_SECTIONS = (
    "Product goals",
    "What counts as free?",
    "Initial product scope",
    "Product principles",
    "Project status",
    "License",
)
LINK_RE = re.compile(r"(?<!!)\[[^\]]+\]\(([^)]+)\)")


def fail(message: str) -> None:
    print(f"ERROR: {message}")
    raise SystemExit(1)


def validate_readme() -> None:
    readme = ROOT / "README.md"
    if not readme.is_file():
        fail("README.md is missing")
    content = readme.read_text(encoding="utf-8")
    for section in REQUIRED_README_SECTIONS:
        if f"## {section}" not in content:
            fail(f"README.md is missing section: {section}")


def validate_local_links() -> None:
    markdown_files = [ROOT / "README.md", *((ROOT / "docs").rglob("*.md"))]
    markdown_files += [ROOT / "CONTRIBUTING.md", ROOT / "SECURITY.md"]
    for file_path in markdown_files:
        if not file_path.is_file():
            continue
        content = file_path.read_text(encoding="utf-8")
        for target in LINK_RE.findall(content):
            target = target.strip()
            if not target or target.startswith(("https://", "http://", "mailto:", "#")):
                continue
            target_path = target.split("#", 1)[0].split("?", 1)[0]
            if not target_path:
                continue
            resolved = (file_path.parent / target_path).resolve()
            if not resolved.is_relative_to(ROOT):
                fail(f"Link escapes repository in {file_path.relative_to(ROOT)}: {target}")
            if not resolved.exists():
                fail(f"Broken local link in {file_path.relative_to(ROOT)}: {target}")


def main() -> None:
    validate_readme()
    validate_local_links()
    print("Documentation validation passed.")


if __name__ == "__main__":
    main()
