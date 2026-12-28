"""Checks the built site and its WebAssembly module: nothing leaves the browser.

Run with `python3 -I tools/check_site.py site/static/fibreplan.wasm site/static/checker.js site/public`.

- The module imports nothing (an empty or absent import section) and exports the functions the page calls.
- The page script inserts report content only as text: no innerHTML, outerHTML, insertAdjacentHTML, document.write.
- The page script has one way to the network, the fetch of its own module: no XMLHttpRequest, WebSocket,
  EventSource, sendBeacon, and no second fetch.
- No page loads a script, style or font from another origin, and every page carries a policy that forbids
  connections and form posts to other origins.

Only the standard library is used.
"""

import re
import sys
from html.parser import HTMLParser
from pathlib import Path

EXPORTS = {"memory", "alloc", "dealloc", "reset", "head_len", "add", "check", "geojson", "map"}
SINKS = re.compile(
    r"\b(innerHTML|outerHTML|insertAdjacentHTML|document\.write|eval\s*\(|new\s+Function"
    r"|XMLHttpRequest|WebSocket|EventSource|sendBeacon|importScripts)"
)
POLICY = ("default-src 'self'", "connect-src 'self'", "form-action 'none'", "base-uri 'none'")


def leb128(data, at):
    value, shift = 0, 0
    while True:
        byte = data[at]
        at += 1
        value |= (byte & 0x7F) << shift
        shift += 7
        if byte < 0x80:
            return value, at


def name(data, at):
    length, at = leb128(data, at)
    return data[at:at + length].decode(), at + length


def check_wasm(path):
    data = Path(path).read_bytes()
    if data[:8] != b"\0asm\x01\0\0\0":
        return [f"{path}: not a WebAssembly module"]
    problems, exports, at = [], set(), 8
    while at < len(data):
        section, at = data[at], at + 1
        size, at = leb128(data, at)
        body = at
        if section == 2:
            count, _ = leb128(data, body)
            if count:
                problems.append(f"{path}: imports {count} items; it must import nothing")
        elif section == 7:
            count, p = leb128(data, body)
            for _ in range(count):
                export, p = name(data, p)
                exports.add(export)
                p += 1
                _, p = leb128(data, p)
        at = body + size
    if missing := EXPORTS - exports:
        problems.append(f"{path}: does not export {', '.join(sorted(missing))}")
    return problems


def check_script(path):
    text = Path(path).read_text()
    problems = [f"{path}:{text.count(chr(10), 0, m.start()) + 1}: {m.group(1)}" for m in SINKS.finditer(text)]
    if (fetches := len(re.findall(r"\bfetch\s*\(", text))) != 1:
        problems.append(f"{path}: {fetches} calls of fetch, only the module's own is allowed")
    return problems


class Page(HTMLParser):
    def __init__(self):
        super().__init__()
        self.loads, self.policy = [], None

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        if tag == "meta" and (attrs.get("http-equiv") or "").lower() == "content-security-policy":
            self.policy = attrs.get("content") or ""
        if tag in ("script", "img", "iframe", "embed", "source", "audio", "video") and attrs.get("src"):
            self.loads.append(attrs["src"])
        if tag == "link" and attrs.get("href") and not {"canonical", "sitemap"} & set((attrs.get("rel") or "").split()):
            self.loads.append(attrs["href"])
        if tag == "object" and attrs.get("data"):
            self.loads.append(attrs["data"])


def foreign(url):
    return re.match(r"^\s*(https?:)?//", url, re.I) is not None


def check_site(root, origin):
    problems = []
    pages = sorted(Path(root).rglob("*.html"))
    if not pages:
        return [f"{root}: no pages"]
    for page in pages:
        parser = Page()
        parser.feed(page.read_text())
        for url in parser.loads:
            if foreign(url) and not url.startswith(origin):
                problems.append(f"{page}: loads {url} from another origin")
        if parser.policy is None:
            problems.append(f"{page}: no Content-Security-Policy")
        else:
            for rule in POLICY:
                if rule not in parser.policy:
                    problems.append(f"{page}: policy lacks {rule}")
    for css in Path(root).rglob("*.css"):
        for m in re.finditer(r"url\(\s*['\"]?([^'\")]+)", css.read_text()):
            if foreign(m.group(1)):
                problems.append(f"{css}: loads {m.group(1)}")
        if "@import" in css.read_text():
            problems.append(f"{css}: @import")
    return problems


def main(wasm, script, public, origin="https://hupe1980.github.io/fibreplan"):
    problems = check_wasm(wasm) + check_script(script) + check_site(public, origin)
    for problem in problems:
        print(problem, file=sys.stderr)
    if problems:
        sys.exit(1)
    print("site: no imports, no HTML sinks, nothing from other origins")


if __name__ == "__main__":
    main(*sys.argv[1:])
