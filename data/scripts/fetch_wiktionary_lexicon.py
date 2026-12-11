#!/usr/bin/env python3
"""Fetch the English Wiktionary Venda lemma list and emit a seed lexicon.

The lexicon file is one word per line with comment headers, which is exactly
what ``Lexicon::from_tsv`` in packages/venda-text accepts. Provenance for every
word is written to a separate JSONL file so the licence and source URL travel
with the data without breaking the single-word-per-line format.
"""

from __future__ import annotations

import argparse
import json
import sys
import time
import unicodedata
import urllib.error
import urllib.parse
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

API = "https://en.wiktionary.org/w/api.php"
CATEGORY = "Category:Venda lemmas"
SOURCE = "en.wiktionary.org"
LICENCE = "CC BY-SA 4.0"
LICENCE_URL = "https://creativecommons.org/licenses/by-sa/4.0/"
USER_AGENT = "ReservoirLexiconFetcher/1.0 (https://github.com/konethegreat/reservoir)"


def request_json(params: dict[str, str]) -> dict:
    query = urllib.parse.urlencode(params)
    req = urllib.request.Request(
        f"{API}?{query}", headers={"User-Agent": USER_AGENT}
    )
    with urllib.request.urlopen(req, timeout=45) as response:
        payload = response.read().decode("utf-8")
    try:
        return json.loads(payload)
    except json.JSONDecodeError as error:
        raise SystemExit(f"Wiktionary returned invalid JSON: {error}") from error


def fetch_members(category: str) -> list[str]:
    titles: list[str] = []
    continuation: dict[str, str] = {}
    while True:
        params = {
            "action": "query",
            "list": "categorymembers",
            "cmtitle": category,
            "cmlimit": "500",
            "cmtype": "page",
            "format": "json",
            "formatversion": "2",
            **continuation,
        }
        data = request_json(params)
        if "error" in data:
            raise SystemExit(f"Wiktionary API error: {data['error']}")
        for member in data.get("query", {}).get("categorymembers", []):
            titles.append(member["title"])
        if "continue" not in data:
            return titles
        continuation = data["continue"]
        time.sleep(0.5)


def rejection_reason(word: str) -> str | None:
    if not word or word != word.strip():
        return "surrounding whitespace"
    if any(ch.isspace() for ch in word):
        return "multi-word entry"
    if unicodedata.normalize("NFC", word) != word:
        return "not NFC-normalized"
    if not any(ch.isalpha() for ch in word):
        return "no letters"
    if "-" in word:
        return "affix entry"
    if len(word) == 1:
        return "single character"
    return None


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--category", default=CATEGORY)
    parser.add_argument(
        "--out-dir",
        type=Path,
        default=Path(__file__).resolve().parents[1] / "lexicons",
    )
    parser.add_argument(
        "--limit", type=int, default=0, help="keep at most N words (0 = all)"
    )
    parser.add_argument(
        "--fetched-at",
        default=datetime.now(timezone.utc).strftime("%Y-%m-%d"),
        help="date recorded in headers and provenance",
    )
    args = parser.parse_args()

    titles = fetch_members(args.category)
    words: list[str] = []
    skipped: dict[str, int] = {}
    for title in sorted(set(titles)):
        reason = rejection_reason(title)
        if reason is None:
            words.append(title)
        else:
            skipped[reason] = skipped.get(reason, 0) + 1
    if args.limit > 0:
        words = words[: args.limit]
    if not words:
        raise SystemExit("no usable words returned; nothing written")

    args.out_dir.mkdir(parents=True, exist_ok=True)
    lexicon_path = args.out_dir / "wiktionary-ve.txt"
    provenance_path = args.out_dir / "wiktionary-ve.provenance.jsonl"
    page_url = f"https://en.wiktionary.org/wiki/{args.category.replace(' ', '_')}"

    header = [
        "# Tshivenda seed lexicon fetched from English Wiktionary.",
        f"# Category: {args.category}",
        f"# Source: {page_url}",
        f"# Licence: {LICENCE} ({LICENCE_URL})",
        f"# Fetched: {args.fetched_at} by data/scripts/fetch_wiktionary_lexicon.py",
        f"# Entries: {len(words)}",
    ]
    lexicon_path.write_text(
        "\n".join(header + words) + "\n", encoding="utf-8", newline="\n"
    )

    records = [
        {
            "word": word,
            "source": SOURCE,
            "source_url": f"https://en.wiktionary.org/wiki/{urllib.parse.quote(word)}",
            "category": args.category,
            "licence": LICENCE,
            "licence_url": LICENCE_URL,
            "fetched_at": args.fetched_at,
        }
        for word in words
    ]
    provenance_path.write_text(
        "".join(json.dumps(record, ensure_ascii=False) + "\n" for record in records),
        encoding="utf-8",
        newline="\n",
    )

    detail = ", ".join(f"{reason}: {count}" for reason, count in sorted(skipped.items()))
    print(
        f"scanned {len(titles)} category members, kept {len(words)}, "
        f"skipped {sum(skipped.values())} ({detail or 'none'})"
    )
    print(f"wrote {lexicon_path}")
    print(f"wrote {provenance_path}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
