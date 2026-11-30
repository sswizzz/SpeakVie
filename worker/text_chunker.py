"""Vietnamese-aware long text chunking for VieNeu-TTS."""

from __future__ import annotations

import re
from dataclasses import dataclass

# Abbreviations (lowercase, without trailing dot) that should not trigger sentence splits
_ABBREVIATIONS = {
    "tp",
    "ts",
    "ths",
    "pgs",
    "gs",
    "bs",
    "ks",
    "ths",
    "mr",
    "mrs",
    "ms",
    "dr",
    "prof",
    "stt",
    "vd",
    "v.v",
    "vv",
    "tr",
    "q",
    "p",
}

_SENTENCE_END_RE = re.compile(r"([.!?…]+)(\s+|$)")
_CLAUSE_SPLIT_RE = re.compile(r"([,;:\u2014]+|\s+-\s+)(\s+|$)")


@dataclass(slots=True)
class TextChunk:
    """Single synthesis unit produced by chunk_vietnamese_text."""

    index: int
    text: str
    is_paragraph_end: bool = False


def _normalize_text(text: str) -> str:
    text = text.replace("\r\n", "\n").replace("\r", "\n")
    # Collapse horizontal whitespace on each line while preserving paragraph breaks
    lines = [re.sub(r"[ \t\f\v]+", " ", line).strip() for line in text.split("\n")]
    return "\n".join(lines).strip()


def _is_non_breaking_dot(text: str, dot_pos: int) -> bool:
    """Return True if a period at dot_pos is part of a decimal/version/abbreviation."""
    if dot_pos < 0 or dot_pos >= len(text) or text[dot_pos] != ".":
        return False

    # Decimal or thousands separator: digit before and digit after (e.g., 3.5 or 1.000.000)
    prev_ch = text[dot_pos - 1] if dot_pos > 0 else ""
    next_ch = text[dot_pos + 1] if dot_pos + 1 < len(text) else ""
    if prev_ch.isdigit() and next_ch.isdigit():
        return True

    # Look backwards to get the token immediately preceding the dot
    start = dot_pos - 1
    while start >= 0 and (text[start].isalnum() or text[start] in "._"):
        start -= 1
    token = text[start + 1 : dot_pos].lower()

    if token in _ABBREVIATIONS:
        return True
    # Single-letter initials like "N. V. A"
    if len(token) == 1 and token.isalpha():
        return True
    # Dotted initials like "T.P" or "U.S"
    if "." in token and all(len(part) <= 2 for part in token.split(".") if part):
        return True

    return False


def _split_sentences(paragraph: str) -> list[str]:
    sentences: list[str] = []
    cursor = 0
    for match in _SENTENCE_END_RE.finditer(paragraph):
        punct = match.group(1)
        punct_start = match.start(1)
        # Skip single period if it belongs to number/abbreviation
        if punct == "." and _is_non_breaking_dot(paragraph, punct_start):
            continue
        end = match.end(1)
        piece = paragraph[cursor:end].strip()
        if piece:
            sentences.append(piece)
        cursor = match.end()

    tail = paragraph[cursor:].strip()
    if tail:
        sentences.append(tail)
    return sentences


def _split_long_piece(piece: str, max_chars: int) -> list[str]:
    """Split an oversized sentence by clause punctuation first, then spaces."""
    if len(piece) <= max_chars:
        return [piece]

    # Split into clause segments keeping delimiters attached
    segments: list[str] = []
    cursor = 0
    for match in _CLAUSE_SPLIT_RE.finditer(piece):
        end = match.end(1)
        seg = piece[cursor:end].strip()
        if seg:
            segments.append(seg)
        cursor = match.end()
    tail = piece[cursor:].strip()
    if tail:
        segments.append(tail)

    results: list[str] = []
    current = ""
    for seg in segments:
        if len(seg) > max_chars:
            if current:
                results.append(current)
                current = ""
            results.extend(_hard_wrap_words(seg, max_chars))
        elif not current:
            current = seg
        elif len(current) + 1 + len(seg) <= max_chars:
            current = f"{current} {seg}"
        else:
            results.append(current)
            current = seg

    if current:
        results.append(current)
    return results


def _hard_wrap_words(text: str, max_chars: int) -> list[str]:
    words = text.split()
    if not words:
        return []
    out: list[str] = []
    current = ""
    for word in words:
        if len(word) > max_chars:
            if current:
                out.append(current)
                current = ""
            # Extreme fallback: split overly long token without spaces
            for i in range(0, len(word), max_chars):
                out.append(word[i : i + max_chars])
            continue
        if not current:
            current = word
        elif len(current) + 1 + len(word) <= max_chars:
            current = f"{current} {word}"
        else:
            out.append(current)
            current = word
    if current:
        out.append(current)
    return out


def chunk_vietnamese_text(
    text: str,
    target_chars: int = 220,
    max_chars: int = 300,
) -> list[TextChunk]:
    """Split Vietnamese text into TTS-friendly chunks preserving word & paragraph boundaries."""
    normalized = _normalize_text(text)
    if not normalized:
        return []

    paragraphs = [p.strip() for p in re.split(r"\n+", normalized) if p.strip()]
    chunks: list[TextChunk] = []

    for para in paragraphs:
        raw_sentences = _split_sentences(para)
        expanded: list[str] = []
        for sent in raw_sentences:
            expanded.extend(_split_long_piece(sent, max_chars=max_chars))

        para_chunks: list[str] = []
        current = ""
        for piece in expanded:
            if not current:
                current = piece
            elif len(current) + 1 + len(piece) <= target_chars:
                current = f"{current} {piece}"
            else:
                para_chunks.append(current)
                current = piece
        if current:
            para_chunks.append(current)

        for idx_in_para, chunk_text in enumerate(para_chunks):
            is_last = idx_in_para == len(para_chunks) - 1
            chunks.append(
                TextChunk(
                    index=len(chunks),
                    text=chunk_text,
                    is_paragraph_end=is_last,
                )
            )

    return chunks
