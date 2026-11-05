"""Readable source transcript of an expanded original field-printer stream.

This decodes the observed bytes, never the old extracted text label. Layout,
sound and timing controls are omitted; non-character graphics retain explicit
tokens. It is a source transcript, not a second text renderer.
"""
import json
from functools import lru_cache
from pathlib import Path


@lru_cache(maxsize=1)
def _glyphs():
    charmap = json.loads((Path(__file__).resolve().parent.parent /
                         'assets/field_message_native/templates.json').read_text())['charmap']
    english, japanese = {}, {}
    in_japanese = False
    for text, raw in charmap.items():
        if text == 'あ':
            in_japanese = True
        if text == 'STRING':
            break  # subsequent entries are operand constants, not characters
        if len(raw) == 1 and raw[0] < 247:
            table = japanese if in_japanese else english
            table.setdefault(raw[0], text if len(text) == 1 else '{' + text + '}')
    return english, japanese


def decode_field_text(raw):
    """Fail on malformed/unexpanded data instead of inventing a transcript."""
    if any(type(b) is not int or not 0 <= b <= 255 for b in raw):
        raise ValueError('field text contains a non-byte')
    english, japanese = _glyphs()
    table, out, at = english, [], 0

    def take(n):
        nonlocal at
        if at + n > len(raw):
            raise ValueError('truncated field text control')
        value = raw[at:at + n]
        at += n
        return value

    while at < len(raw):
        byte = take(1)[0]
        if byte == 255:
            if at != len(raw):
                raise ValueError('field text data follows EOS')
            return ''.join(out)
        if byte in (250, 251, 254):  # paragraph, scroll, newline
            out.append('\n')
        elif byte == 253:
            raise ValueError('unexpanded field text placeholder')
        elif byte == 252:
            code = take(1)[0]
            if code in (1, 2, 3, 5, 6, 8, 12, 13, 14, 17, 18, 19, 20):
                args = take(1)
            elif code == 4:
                args = take(3)
            elif code in (11, 16):
                args = take(2)
            elif code in (7, 9, 10, 15, 21, 22, 23, 24):
                args = []
            else:
                raise ValueError(f'unknown field text control {code:02x}')
            if code == 21:
                table = japanese
            elif code == 22:
                table = english
            elif code == 12:
                # Preserve ESCAPE explicitly: original RenderText peeks at
                # the following byte without consuming it, unlike a literal.
                out.append(f'{{ESCAPE {args[0]}}}')
        elif byte in (248, 249):
            name = 'KEYPAD_ICON' if byte == 248 else 'EXTRA_SYMBOL'
            out.append('{' + name + ' ' + str(take(1)[0]) + '}')
        elif byte == 247:
            raise ValueError('unconnected dynamic field text')
        else:
            out.append(table.get(byte, f'{{GLYPH {byte:02X}}}'))
    raise ValueError('field text lacks EOS')
