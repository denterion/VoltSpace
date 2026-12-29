"""Check tracked Markdown formatting, local destinations and heading links."""

import posixpath
import re
import subprocess
from pathlib import Path
from urllib.parse import unquote, urlsplit

from markdown_it import MarkdownIt

files = set(subprocess.check_output(["git", "ls-files", "-z"]).decode().split("\0"))
directories = {parent.as_posix() for f in files for parent in Path(f).parents}
parser = MarkdownIt().enable("table")
headings = {}
links = []
errors = []

for name in sorted(files):
    if not name.endswith(".md"):
        continue
    source = Path(name).read_text(encoding="utf-8")
    if not source.endswith("\n") or source.endswith("\n\n"):
        errors.append(f"{name}: expected one final newline")
    for number, line in enumerate(source.splitlines(), 1):
        if line != line.rstrip() or re.match(r"^#{1,6}[^# ]", line):
            errors.append(f"{name}:{number}: check trailing whitespace and heading spacing")

    headings[name] = set()
    tokens = parser.parse(source)
    for index, token in enumerate(tokens):
        if token.type != "inline":
            continue
        if tokens[index - 1].type == "heading_open":
            title = "".join(t.content for t in token.children if t.type in ("text", "code_inline"))
            slug = re.sub(r"[^\w -]", "", title.lower()).replace(" ", "-")
            headings[name].add(slug)
        for child in token.children:
            url = child.attrGet("href") or child.attrGet("src")
            if url:
                links.append((name, token.map[0] + 1, url))

for name, number, url in links:
    parsed = urlsplit(url)
    if parsed.scheme or parsed.netloc:
        if parsed.scheme not in ("https", "http", "mailto") or (
            parsed.scheme != "mailto" and not parsed.hostname
        ):
            errors.append(f"{name}:{number}: invalid external URL {url}")
        continue
    path = unquote(parsed.path)
    target = posixpath.normpath(posixpath.join(posixpath.dirname(name), path)) if path else name
    if target not in files and target not in directories:
        errors.append(f"{name}:{number}: missing {target}")
    elif parsed.fragment and target in headings and unquote(parsed.fragment) not in headings[target]:
        errors.append(f"{name}:{number}: unknown heading in {url}")

if errors:
    raise SystemExit("\n".join(errors))
print(f"Checked {len(headings)} documents and {len(links)} destinations.")
