#!/usr/bin/env python3
"""Build the product's native-ID dictionary from the ROM-verified reference.

Original-C replay output is deliberately not a product input. The separate
replay tests consume it only as independent expected bytes.
"""
import hashlib
import json
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
REFERENCE = ROOT / "assets/recreation-mailbox/reference/easy-chat-native-001"
ALPHA_REFERENCE = ROOT / "assets/recreation-mailbox/reference/easy-chat-alpha-native-001"
ART_REFERENCE = ROOT / "assets/recreation-mailbox/reference/easy-chat-alpha-art-001"
DEST = ROOT / "firered/assets/easy_chat_native"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    words = sorted(json.loads((REFERENCE / "words.json").read_text()), key=lambda row: row["id"])
    assert len(words) == 1813 and len({row["id"] for row in words}) == 1813
    blob, index = bytearray(), bytearray()
    for row in words:
        raw = bytes.fromhex(row["encoded_hex"])
        assert raw[-1] == 0xff and 0xff not in raw[:-1]
        index.extend(struct.pack("<HHI", row["id"], len(raw), len(blob)))
        blob.extend(raw)
    source_groups = json.loads((REFERENCE / "groups.json").read_text())
    groups = []
    for group in source_groups:
        number = group["group"]
        entries = sorted((word for word in words if word["group"] == number),
                         key=lambda word: word["table_position"])
        raw = bytes.fromhex(group["raw_table_hex"])
        assert len(entries) == group["num_words"]
        if group["kind"] == "valueList":
            order = [number << 9 | value for value, in struct.iter_unpack("<H", raw)]
        else:
            # Native iteration uses wordInfo[i].alphabeticalOrder, then tests
            # wordInfo[alphabeticalOrder].enabled. Filtering the first N table
            # entries loses both the permutation and the enable identity.
            order = [number << 9 | alphabetical
                     for _, alphabetical, _ in struct.iter_unpack("<III", raw)]
        assert len(order) == len(entries)
        assert set(order) == {word["id"] for word in entries}
        groups.append({
            "native_id": number,
            "id": group["native_macro"].removeprefix("EC_GROUP_"),
            "name": group["name"],
            "num_words": group["num_words"],
            "enabled_words": group["num_enabled"],
            "words": [word["source_spelling"] for word in entries],
            "word_ids": [word["id"] for word in entries],
            "alphabetical_order": order,
            "enabled": [word["enabled_static"] for word in entries],
            "species_keys": [word["symbol"].removeprefix("SPECIES_")
                             if number in (0, 21) else None for word in entries],
        })
    assert [group["native_id"] for group in groups] == list(range(22))
    letters = json.loads((ALPHA_REFERENCE / "letter-tables.json").read_text())
    assert [row["letter"] for row in letters] == list(range(27))
    keyboard = json.loads((ALPHA_REFERENCE / "keyboard.json").read_text())
    keyboard["encoded_rows"] = [list(bytes.fromhex(row["encoded_hex"])) for row in keyboard["rows"]]
    outputs = {"index.bin": index, "words.bin": blob,
               "writer-groups.json": (json.dumps(groups, ensure_ascii=False, indent=2) + "\n").encode(),
               "writer-alphabet.json": (json.dumps([row["raw_u16"] for row in letters]) + "\n").encode(),
               "writer-keyboard.json": (json.dumps(keyboard, ensure_ascii=False, indent=2) + "\n").encode(),
               "valid-word-ids.bin": (REFERENCE / "valid-word-ids.bin").read_bytes()}
    for name in ("mode.rgba", "button_window.rgba"):
        outputs[name] = (ART_REFERENCE / name).read_bytes()
    DEST.mkdir(parents=True, exist_ok=True)
    for name, data in outputs.items():
        (DEST / name).write_bytes(data)
    manifest = {
        "schema": 3, "native_word_count_including_disabled": len(words),
        "preserves_duplicate_spelling_ids": True, "product_input_includes_original_C_expected": False,
        "inputs": {str((REFERENCE / name).relative_to(ROOT)): digest(REFERENCE / name)
                   for name in ("manifest.json", "words.json", "groups.json", "valid-word-ids.bin")},
        "outputs": {name: {"sha256": digest(DEST / name), "bytes": len(data)} for name, data in outputs.items()},
        "producer_sha256": digest(Path(__file__)),
        "alphabet_inputs": {str((ALPHA_REFERENCE / name).relative_to(ROOT)): digest(ALPHA_REFERENCE / name)
                            for name in ("manifest.json", "letter-tables.json", "keyboard.json")},
        "art_inputs": {str((ART_REFERENCE / name).relative_to(ROOT)): digest(ART_REFERENCE / name)
                       for name in ("manifest.json", "mode.rgba", "button_window.rgba")},
    }
    (DEST / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    print(json.dumps({"status": "generated_native_product_dictionary", "words": len(words)}))


if __name__ == "__main__":
    main()
