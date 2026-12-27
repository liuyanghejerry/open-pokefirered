#!/usr/bin/env python3
"""Fault injection for the architecture guard; no game build or retained output."""
from pathlib import Path
import hashlib
import tempfile
import unittest
from unittest.mock import patch

import check_architecture
from check_architecture import check


class ArchitectureChecks(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="firered-architecture-")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        members = ["firered-data", "firered-app", "firered-web", "firered-mobile"]
        self.workspace = self.root / "Cargo.toml"
        self.workspace.write_text('[workspace]\nmembers = [' + ','.join(
            f'"crates/{name}"' for name in members) + ']\n')
        for name in members:
            self.manifest(name).parent.mkdir(parents=True)
            self.manifest(name).write_text(f'[package]\nname = "{name}"\n')
        for name, dependencies in {
            "firered-app": ['data = { package = "firered-data", path = "../firered-data" }'],
            "firered-web": ['app = { package = "firered-app", path = "../firered-app" }'],
            "firered-mobile": ['app = { package = "firered-app", path = "../firered-app", default-features = false }'],
        }.items():
            self.append(name, '[dependencies]\n' + '\n'.join(dependencies) + '\n')
        self.source = self.root / "crates/firered-app/src"
        self.source.mkdir()
        for filename in ("game.rs", "battle.rs", "double_battle.rs"):
            (self.source / filename).write_text("// Compatibility facade.\n")

    def manifest(self, name):
        return self.root / "crates" / name / "Cargo.toml"

    def append(self, name, text):
        path = self.manifest(name)
        path.write_text(path.read_text() + text)

    def failures(self):
        return "\n".join(check(self.root))

    def test_shared_game_and_disabled_optional_controls_pass(self):
        self.append("firered-app", '[features]\ndefault = []\nclick-navigation = []\n')
        self.assertEqual(check(self.root), [])

    def test_engine_dependencies_share_an_immutable_upstream_revision(self):
        revision = "a" * 40
        self.workspace.write_text(self.workspace.read_text() + f'''[workspace.dependencies]
renderer = {{ package = "dotzuki-renderer", git = "https://example.test/engine", rev = "{revision}" }}
''')
        self.append("firered-app", 'renderer = { workspace = true }\n')
        self.append("firered-web", f'engine = {{ package = "dotzuki-web", git = "https://example.test/engine", rev = "{revision}" }}\n')
        self.assertEqual(check(self.root), [])
        path = self.manifest("firered-web")
        path.write_text(path.read_text().replace(revision, "b" * 40))
        self.assertIn("share one upstream revision", self.failures())
        path.write_text(path.read_text().replace("b" * 40, "main"))
        self.assertIn("full commit hash", self.failures())

    def test_engine_copies_and_local_overrides_are_rejected(self):
        vendor = self.root / "third_party/dotzuki-renderer"
        vendor.mkdir(parents=True)
        (vendor / "Cargo.toml").write_text('[package]\nname = "dotzuki-renderer"\n')
        self.workspace.write_text(self.workspace.read_text() + '''[patch."https://example.test/engine"]
renderer = { package = "dotzuki-renderer", path = "third_party/dotzuki-renderer" }
''')
        self.append("firered-app", 'host = { package = "dotzuki-app", path = "../../../engine" }\n')
        failures = self.failures()
        self.assertIn("move shared engine changes to dotzuki", failures)
        self.assertIn("local engine patch must be upstreamed", failures)
        self.assertIn("use a pinned upstream engine dependency", failures)

    def test_target_specific_renamed_reverse_dependency_is_rejected(self):
        self.append("firered-data", '''[target.'cfg(unix)'.dependencies]
runtime = { package = "firered-app", path = "../firered-app" }
''')
        self.assertIn("firered-data -> firered-app", self.failures())

    def test_inherited_path_is_resolved_from_workspace(self):
        self.workspace.write_text(self.workspace.read_text() + '''[workspace.dependencies]
host = { path = "crates/firered-web" }
''')
        self.append("firered-app", '[build-dependencies]\nhost = { workspace = true }\n')
        self.assertIn("firered-app -> firered-web", self.failures())

    def test_shells_cannot_depend_on_each_other_even_for_tests(self):
        self.append("firered-mobile", '[dev-dependencies]\nweb = { package = "firered-web", version = "0.1" }\n')
        self.assertIn("firered-mobile -> firered-web (dev-dependencies", self.failures())

    def test_default_alias_cannot_hide_pointer_controls(self):
        self.append("firered-app", '''[features]
default = ["controls"]
controls = ["click-navigation"]
click-navigation = []
''')
        self.assertIn("default build enables click-navigation", self.failures())

    def test_forwarded_alias_reaches_dependency_feature(self):
        self.append("firered-app", '[features]\npointer = ["click-navigation"]\nclick-navigation = []\n')
        self.append("firered-web", '[features]\ndefault = ["app/pointer"]\n')
        self.assertIn("firered-app: default build enables click-navigation", self.failures())

    def test_dependency_feature_list_is_checked(self):
        path = self.manifest("firered-web")
        path.write_text(path.read_text().replace('path = "../firered-app"',
                        'path = "../firered-app", features = ["click-navigation"]'))
        self.assertIn("firered-web -> app: default build enables click-navigation", self.failures())

    def test_weak_forwarding_does_not_activate_optional_dependency(self):
        path = self.manifest("firered-web")
        path.write_text(path.read_text().replace('path = "../firered-app"',
                        'path = "../firered-app", optional = true'))
        self.append("firered-web", '''[features]
default = ["app?/click-navigation"]
''')
        self.assertEqual(check(self.root), [])
        path.write_text(path.read_text().replace('default = ["app?/click-navigation"]',
                        'default = ["app?/click-navigation", "dep:app"]'))
        self.assertIn("default build enables click-navigation", self.failures())

    def test_inherited_features_survive_local_feature_addition(self):
        self.workspace.write_text(self.workspace.read_text() + '''[workspace.dependencies]
app = { package = "firered-app", path = "crates/firered-app", features = ["click-navigation"] }
''')
        path = self.manifest("firered-web")
        path.write_text(path.read_text().replace(
            'app = { package = "firered-app", path = "../firered-app" }',
            'app = { workspace = true, features = ["audio-mixer"] }'))
        self.assertIn("default build enables click-navigation", self.failures())

    def test_facade_limit_and_missing_file_are_failures(self):
        (self.source / "battle.rs").write_text("// More facade content.\n" * 821)
        (self.source / "game.rs").unlink()
        self.assertIn("battle.rs: 821 lines exceeds 820", self.failures())
        self.assertIn("missing compatibility facade", self.failures())

    def test_frozen_pre_split_file_must_remain_byte_identical(self):
        path = self.source / "game.rs"
        content = b"// Frozen predecessor.\n" * 551
        path.write_bytes(content)
        with patch.dict(check_architecture.LEGACY_FACADES,
                        {"game.rs": hashlib.sha256(content).hexdigest()}):
            notes = []
            self.assertEqual(check(self.root, notes=notes), [])
            self.assertEqual(len(notes), 1)
            path.write_bytes(content.replace(b"predecessor", b"replacement", 1))
            self.assertIn("game.rs: 551 lines exceeds 550", self.failures())

    def test_new_crate_needs_an_explicit_boundary(self):
        path = self.manifest("firered-mobile")
        path.write_text(path.read_text().replace('name = "firered-mobile"', 'name = "another-game"'))
        self.assertIn("another-game: declare its responsibility", self.failures())

    def test_external_assets_rust_source_mounts_are_rejected(self):
        (self.source / "external.rs").write_text(
            '#[path = "../../../../assets/recreation-demo/tests.rs"]\nmod tests;\n'
        )
        self.assertIn("mounts external Rust source", self.failures())
        (self.source / "external.rs").write_text(
            'include!("../../../../assets/recreation-demo/fragment.rs");\n'
        )
        self.assertIn("mounts external Rust source", self.failures())

    def test_excluded_standalone_shell_is_checked_for_engine_and_boundary_rules(self):
        revision = "a" * 40
        self.workspace.write_text(self.workspace.read_text() + f'''exclude = ["crates/firered-gba"]
[workspace.dependencies]
renderer = {{ package = "dotzuki-renderer", git = "https://example.test/engine", rev = "{revision}" }}
''')
        self.append("firered-app", 'renderer = { workspace = true }\n')
        gba_toml = self.manifest("firered-gba")
        gba_toml.parent.mkdir(parents=True)
        gba_toml.write_text(f'''[package]
name = "firered-gba"
[dependencies]
app = {{ package = "firered-app", path = "../firered-app", default-features = false }}
renderer = {{ package = "dotzuki-renderer", git = "https://example.test/engine", rev = "{revision}" }}
''')
        self.assertEqual(check(self.root), [])
        gba_toml.write_text(gba_toml.read_text().replace(revision, "b" * 40))
        self.assertIn("share one upstream revision", self.failures())

    def test_platform_dependencies_are_rejected_in_shared_crates(self):
        self.append("firered-web", 'wasm-bindgen = "0.2"\n')
        self.assertEqual(check(self.root), [])
        self.append("firered-app", '''[target.'cfg(target_arch = "wasm32")'.dependencies]
web-sys = { version = "0.3", optional = true }
''')
        self.assertIn("browser/window dependency belongs in platform shell", self.failures())

    def test_non_test_facade_path_mounts_are_rejected(self):
        (self.source / "game.rs").write_text(
            '#[cfg(test)]\n#[path = "game/tests.rs"]\nmod tests;\n'
        )
        self.assertEqual(check(self.root), [])
        (self.source / "game.rs").write_text(
            '#[path = "trainer_card_game.rs"]\nmod trainer_card_game;\n'
        )
        self.assertIn("non-test #[path = \"trainer_card_game.rs\"] on mod trainer_card_game", self.failures())

    def test_gba_ppu_global_synchronized_state_is_rejected(self):
        ppu = self.source / "gba_ppu.rs"
        ppu.write_text("pub struct TilesetDirtyTracker { bits: core::cell::Cell<[u32; 32]> }\n")
        self.assertEqual(check(self.root), [])
        ppu.write_text("static DIRTY: std::sync::Mutex<[u32; 32]> = std::sync::Mutex::new([0; 32]);\n")
        self.assertIn("gba_ppu.rs: global mutable/synchronized static state is forbidden", self.failures())

    def test_god_struct_field_watermark_and_flat_tools_limit_are_enforced(self):
        state_dir = self.source / "double_battle"
        state_dir.mkdir()
        fields = "\n".join(f"    pub f{i}: u8," for i in range(161))
        (state_dir / "state.rs").write_text(f"pub struct DoubleBattle {{\n{fields}\n}}\n")
        self.assertIn("DoubleBattle has 161 top-level fields (limit 160)", self.failures())
        (state_dir / "state.rs").write_text("pub struct DoubleBattle { pub ok: u8 }\n")
        tools = self.root / "tools"
        tools.mkdir()
        for idx in range(21):
            (tools / f"script_{idx}.py").write_text("# flat tool\n")
        self.assertIn("tools/: 21 top-level files exceeds 20", self.failures())

    def test_bare_metal_gba_rejects_host_std_studio_or_pcm_features(self):
        gba_dir = self.root / "crates/firered-gba"
        gba_dir.mkdir(parents=True)
        root_toml = self.root / "Cargo.toml"
        root_toml.write_text(
            root_toml.read_text().replace(
                'members = [',
                'exclude = ["crates/firered-gba"]\nmembers = [',
            )
        )
        (gba_dir / "Cargo.toml").write_text(
            '[package]\nname = "firered-gba"\nversion = "0.1.0"\nedition = "2021"\n'
            '[dependencies]\nfirered-data = { path = "../firered-data", default-features = false, features = ["serde"] }\n'
            'firered-app = { path = "../firered-app", default-features = false }\n'
        )
        self.assertEqual(check(self.root), [])
        (gba_dir / "Cargo.toml").write_text(
            '[package]\nname = "firered-gba"\nversion = "0.1.0"\nedition = "2021"\n'
            '[dependencies]\nfirered-data = { path = "../firered-data", default-features = false, features = ["pcm-assets"] }\n'
            'firered-app = { path = "../firered-app" }\n'
        )
        failures = self.failures()
        self.assertIn("forbidden host/Studio features enabled on bare-metal target: pcm-assets", failures)
        self.assertIn("firered-gba -> firered-app: must set default-features = false", failures)


if __name__ == "__main__":
    unittest.main()
