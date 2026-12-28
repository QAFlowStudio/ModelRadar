from pathlib import Path
import json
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

def flatten_translation_keys(value: dict, prefix: str = "") -> dict:
    flattened = {}
    for key, item in value.items():
        full_key = f"{prefix}.{key}" if prefix else key
        if isinstance(item, dict):
            flattened.update(flatten_translation_keys(item, full_key))
        else:
            flattened[full_key] = item
    return flattened

def validate_localization() -> None:
    locale_dir = ROOT / "apps" / "desktop" / "src" / "locales"
    locale_files = {"en": locale_dir / "en.json", "zh-CN": locale_dir / "zh-CN.json"}
    translations = {}
    for language, path in locale_files.items():
        if not path.is_file():
            fail(f"Missing localization resource: {path.relative_to(ROOT)}")
        try:
            data = json.loads(path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as error:
            fail(f"Invalid JSON in {path.relative_to(ROOT)}: {error}")
        if not isinstance(data, dict):
            fail(f"Localization resource must be a JSON object: {path.relative_to(ROOT)}")
        translations[language] = flatten_translation_keys(data)

    english_keys = set(translations["en"])
    chinese_keys = set(translations["zh-CN"])
    if english_keys != chinese_keys:
        missing_zh = sorted(english_keys - chinese_keys)
        missing_en = sorted(chinese_keys - english_keys)
        fail(f"Localization keys differ; missing zh-CN: {missing_zh}; missing en: {missing_en}")

    for language, entries in translations.items():
        empty_keys = sorted(key for key, value in entries.items() if not isinstance(value, str) or not value.strip())
        if empty_keys:
            fail(f"Empty or non-string {language} translations: {empty_keys}")

TAG_RE = re.compile(r"<([a-zA-Z][\w-]*)\b([^>]*)>", re.DOTALL)
ATTR_RE = re.compile(r"([\w-]+)=\"([^\"]*)\"")
GITHUB_BLOB_RE = re.compile(r"https://github\.com/QAFlowStudio/ModelRadar/blob/(?:main|fix/v1-foundation-quality-gates)/([^\s\"'#?]+)")

def validate_website() -> None:
    path = ROOT / "website" / "index.html"
    if not path.is_file():
        fail("website/index.html is missing")
    content = path.read_text(encoding="utf-8")
    body = re.sub(r"<(style|script)\b[^>]*>.*?</\1>", "", content, flags=re.DOTALL | re.IGNORECASE)
    if "\\n" in body:
        fail("website/index.html contains a literal '\\n' escape in page markup")

    ids = {value for name, value in ATTR_RE.findall(body) if name == "id"}
    for tag, attrs in TAG_RE.findall(body):
        values = dict(ATTR_RE.findall(attrs))
        for suffix in ("", "-html"):
            en_key, zh_key = f"data-en{suffix}", f"data-zh{suffix}"
            if (en_key in values) != (zh_key in values):
                fail(f"Unpaired localization attribute on <{tag}> in website/index.html: {en_key}/{zh_key}")
            for key in (en_key, zh_key):
                if key in values and not values[key].strip():
                    fail(f"Empty {key} on <{tag}> in website/index.html")
        href = values.get("href", "")
        if href.startswith("#") and href != "#" and href[1:] not in ids:
            fail(f"Broken internal anchor in website/index.html: {href}")
        match = GITHUB_BLOB_RE.match(href)
        if match and not (ROOT / match.group(1)).is_file():
            fail(f"Broken repository document link in website/index.html: {href}")

def main() -> None:
    validate_readme()
    validate_local_links()
    validate_localization()
    validate_website()
    print("Documentation, localization and website validation passed.")

if __name__ == "__main__":
    main()
