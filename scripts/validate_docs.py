from pathlib import Path
import re
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parents[1]
REQUIRED_README_HEADINGS = (
    "Product principles",
    "Free-access categories",
    "Product direction",
    "Technology",
    "Repository status",
    "License",
)
LINK_RE = re.compile(r"!?\[[^\]]*\]\(([^)]+)\)")
HEADING_RE = re.compile(r"^#{1,6}\s+(.+?)\s*#*\s*$", re.MULTILINE)

def fail(message: str) -> None:
    print(f"ERROR: {message}")
    raise SystemExit(1)

def heading_anchor(heading: str) -> str:
    heading = re.sub(r"[^\w\- ]", "", heading.lower())
    return re.sub(r"\s+", "-", heading.strip())

def validate_readme() -> None:
    readme = ROOT / "README.md"
    if not readme.is_file():
        fail("README.md is missing")
    headings = set(HEADING_RE.findall(readme.read_text(encoding="utf-8")))
    for heading in REQUIRED_README_HEADINGS:
        if heading not in headings:
            fail(f"README.md is missing required section: {heading}")

def validate_local_links() -> None:
    markdown_files = [ROOT / "README.md", *ROOT.joinpath("docs").rglob("*.md")]
    markdown_files.extend((ROOT / "CONTRIBUTING.md", ROOT / "SECURITY.md"))
    for file_path in markdown_files:
        if not file_path.is_file():
            continue
        content = file_path.read_text(encoding="utf-8")
        headings = {heading_anchor(h) for h in HEADING_RE.findall(content)}
        for raw_target in LINK_RE.findall(content):
            target = unquote(raw_target.strip().split()[0].strip("<>"))
            if not target or target.startswith(("https://", "http://", "mailto:", "data:")):
                continue
            target_path, separator, fragment = target.partition("#")
            target_path = target_path.split("?", 1)[0]
            if target_path:
                resolved = (file_path.parent / target_path).resolve()
                if not resolved.is_relative_to(ROOT):
                    fail(f"Link escapes repository in {file_path.relative_to(ROOT)}: {target}")
                if not resolved.exists():
                    fail(f"Broken local link in {file_path.relative_to(ROOT)}: {target}")
                if separator and fragment and resolved.is_file() and resolved.suffix.lower() == ".md":
                    target_content = resolved.read_text(encoding="utf-8")
                    target_headings = {heading_anchor(h) for h in HEADING_RE.findall(target_content)}
                    if fragment not in target_headings:
                        fail(f"Broken Markdown anchor in {file_path.relative_to(ROOT)}: {target}")
            elif separator and fragment and fragment not in headings:
                fail(f"Broken Markdown anchor in {file_path.relative_to(ROOT)}: {target}")

def main() -> None:
    validate_readme()
    validate_local_links()
    print("Documentation validation passed.")

if __name__ == "__main__":
    main()
