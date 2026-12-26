"""Exercise the scripts in a temporary home without changing the host."""

import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
import unittest

REPO = Path(__file__).resolve().parents[1]


class BootstrapTests(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory(prefix="dotfiles-test-")
        self.addCleanup(temporary.cleanup)
        self.root = Path(temporary.name).resolve()
        self.home = self.root / "home with spaces"
        self.repo = self.home / ".dotfiles"
        self.bin = self.root / "brew" / "bin"
        self.bin.mkdir(parents=True)
        (self.repo / "scripts").mkdir(parents=True)
        for name in ("aerospace", "ghostty", "nvim", "leaf", "sketchybar", "mise", "gh", "git", "tmux", "zsh"):
            shutil.copytree(REPO / name, self.repo / name, symlinks=True)
        for name in ("Brewfile", "mise.toml"):
            shutil.copyfile(REPO / name, self.repo / name)
        self.log = self.root / "commands"
        self.preference_file = self.root / "preferences.json"
        self.env = {
            "HOME": str(self.home), "PATH": f"{self.bin}:/usr/bin:/bin",
            "TMPDIR": str(self.root), "LOG": str(self.log),
            "PREFERENCES": str(self.preference_file), "MOCK_BIN": str(self.bin), "MOCK_ROOT": str(self.root),
        }
        # Redirect fixed system paths in the fixture. The real scripts always
        # use the system defaults tool and the native Apple Silicon brew prefix.
        for name in ("bootstrap", "link-configs", "macos-settings", "install-macos-apps", "migrate-nix-to-mise"):
            original = (REPO / "scripts" / f"{name}.sh").read_text()
            script = original.replace("/opt/homebrew", str(self.bin.parent))
            script = script.replace('"/Applications/', f'"{self.root}/Applications/')
            for command in ("defaults", "killall", "xcrun", "xcode-select", "curl"):
                script = script.replace(f"/usr/bin/{command}", f"{self.bin}/{command}")
            if name == "migrate-nix-to-mise":
                script = script.replace("/nix/", f"{self.root}/nix/")
                script = script.replace("/run/current-system", f"{self.root}/run/current-system")
                script = script.replace("/usr/bin/otool", f"{self.bin}/otool")
                script = script.replace("/usr/bin/env -i", "/usr/bin/env")
                script = script.replace("/bin/zsh -lc", f"{self.bin}/zsh -lc")
                script = script.replace("/usr/bin:/bin:/usr/sbin:/sbin", f"{self.bin}:/usr/bin:/bin")
            (self.repo / "scripts" / f"{name}.sh").write_text(script)

        self.mock("uname", '''case "$1" in -s) echo Darwin ;; -m) echo arm64 ;; esac''')
        self.mock("xcode-select", 'exit 0')
        self.mock("xcrun", 'exit 0')
        self.mock("killall", 'echo "killall $*" >> "$LOG"')
        self.mock("mise", '''
            echo "mise $*" >> "$LOG"
            if [[ "$1" == install && "${2:-}" == github:cargo-bins/cargo-binstall ]]; then
                test "${FAIL_BINSTALL:-0}" = 0
            elif [[ "$1" == where && "$2" == github:cargo-bins/cargo-binstall ]]; then
                echo "$MOCK_BIN"
            elif [[ "$1" == exec ]]; then
                test "${FAIL_VERIFY:-0}" = 0 || exit 1
                shift 2
                "$@"
            elif [[ "$1" == reshim ]]; then
                shims="$HOME/.local/share/mise/shims"
                mkdir -p "$shims"
                for tool in nvim tmux gh rg node python; do
                    ln -sf "$MOCK_BIN/mise" "$shims/$tool"
                done
            fi
        ''')
        self.mock("cargo-binstall", 'test "$1" = -V')
        self.mock("git", 'echo "git $*" >> "$LOG"')
        self.mock("lua", '''
            module="${LUA_CPATH%/*}/sketchybar.so"
            test -f "$module"
        ''')
        self.mock("make", '''
            echo "make $*" >> "$LOG"
            destination="${!#}"
            destination="${destination#INSTALL_DIR=}"
            mkdir -p "$destination"
            touch "$destination/sketchybar.so"
        ''')
        self.mock("brew-template", '''
            echo "brew $*" >> "$LOG"
            case "$1 $2" in
                "--repository ") echo "${MOCK_BIN%/bin}" ;;
                "list --cask") test "$3" = discord ;;
                "bundle install") test "${FAIL_BUNDLE:-0}" = 0 ;;
                "install --cask") test "$3" != "${FAIL_CASK:-}" ;;
            esac
        ''')
        self.mock("curl", '''
            echo 'Homebrew installer downloaded' >> "$LOG"
            cat > "${!#}" <<'EOF'
cp "$MOCK_BIN/brew-template" "$MOCK_BIN/brew"
EOF
        ''')
        defaults = self.bin / "defaults"
        defaults.write_text(f"#!{sys.executable}\n" + '''import json, os, sys
from pathlib import Path

operation, domain, name, *arguments = sys.argv[1:]
state = Path(os.environ["PREFERENCES"])
preferences = json.loads(state.read_text()) if state.exists() else {}
key = f"{domain} {name}"
if operation == "write":
    kind, value = arguments
    if kind == "-bool":
        assert value in ("true", "false"), value
    preferences[key] = [kind, value]
    state.write_text(json.dumps(preferences))
    with open(os.environ["LOG"], "a") as log:
        print("defaults write", key, kind, value, file=log)
else:
    if key not in preferences:
        raise SystemExit(1)
    kind, value = preferences[key]
    if operation == "read-type":
        print("Type is", {"-bool": "boolean", "-int": "integer", "-float": "float", "-string": "string"}[kind])
    else:
        print({"true": "1", "false": "0"}.get(value, value) if kind == "-bool" else value)
''')
        defaults.chmod(0o755)

    def mock(self, command, body):
        path = self.bin / command
        path.write_text("#!/bin/bash\n" + body + "\n")
        path.chmod(0o755)

    def run_script(self, name, *args, input_text="", status=0, **env):
        result = subprocess.run(
            ["/bin/bash", self.repo / "scripts" / f"{name}.sh", *args],
            env=self.env | env, input=input_text, capture_output=True, text=True,
        )
        self.assertEqual(result.returncode, status, result.stdout + result.stderr)
        return result.stdout + result.stderr

    def commands(self):
        return self.log.read_text().splitlines() if self.log.exists() else []

    def test_link_preview_apply_and_rerun_preserve_app_state(self):
        state = self.home / ".config/gh/hosts.yml"
        state.parent.mkdir(parents=True)
        state.write_text("machine-local fixture")
        self.run_script("link-configs", "--check")
        self.assertFalse((self.home / ".zshrc").exists())
        self.run_script("link-configs")
        config = self.home / ".config"
        self.assertEqual((config / "gh/config.yml").resolve(), self.repo / "gh/config.yml")
        self.assertEqual((config / "mise/config.toml").resolve(), self.repo / "mise/config.toml")
        shell_config = self.home / ".zshrc"
        inode = shell_config.lstat().st_ino
        self.run_script("link-configs")
        self.assertEqual(shell_config.lstat().st_ino, inode)
        self.assertEqual(state.read_text(), "machine-local fixture")

    def test_link_conflicts_stop_before_writes(self):
        (self.home / ".zshrc").symlink_to(self.home / "missing-target")
        (self.home / ".gitconfig").write_text("keep")
        outside = self.root / "foreign-config"
        outside.mkdir()
        (self.home / ".config").symlink_to(outside)
        output = self.run_script("link-configs", status=1)
        for conflict in (".zshrc", ".gitconfig", ".config"):
            self.assertIn(conflict, output)
        self.assertFalse((self.home / ".tmux.conf").exists())
        self.assertFalse(list(outside.iterdir()))
        self.assertEqual((self.home / ".gitconfig").read_text(), "keep")

    def test_settings_preview_apply_and_unchanged_rerun(self):
        output = self.run_script("macos-settings", "--check", status=1)
        self.assertIn("KeyRepeat: (unset) -> 2", output)
        self.assertFalse(self.preference_file.exists())
        self.assertEqual(self.commands(), [])
        self.run_script("macos-settings")
        self.assertEqual(json.loads(self.preference_file.read_text()), {
            "com.apple.dock autohide": ["-bool", "true"],
            "com.apple.dock mru-spaces": ["-bool", "false"],
            "com.apple.dock show-recents": ["-bool", "false"],
            "com.apple.finder AppleShowAllExtensions": ["-bool", "true"],
            "NSGlobalDomain AppleInterfaceStyle": ["-string", "Dark"],
            "NSGlobalDomain KeyRepeat": ["-float", "2"],
            "NSGlobalDomain InitialKeyRepeat": ["-float", "15"],
            "NSGlobalDomain com.apple.swipescrolldirection": ["-bool", "false"],
            "com.apple.AppleMultitouchTrackpad Clicking": ["-int", "0"],
        })
        commands = self.commands()
        self.assertEqual(commands[-2:], ["killall Dock", "killall Finder"])
        self.run_script("macos-settings", "--check")
        self.run_script("macos-settings")
        self.assertEqual(self.commands(), commands)

    def test_bootstrap_install_failure_then_retry(self):
        output = self.run_script("bootstrap", status=1, FAIL_BUNDLE="1")
        self.assertIn("Bootstrap failed while installing required Homebrew packages", output)
        self.assertFalse((self.home / ".zshrc").exists())
        self.assertTrue((self.bin / "brew").exists())
        self.run_script("bootstrap")
        self.assertIn("mise run install-sketchybar-helper --if-needed", self.commands())
        self.assertEqual(self.commands()[-1], "brew services start felixkratz/formulae/sketchybar")
        manifest = (self.repo / "Brewfile").read_text()
        self.assertEqual(
            set(re.findall(r'^(?:brew|cask) "([^"]*(?:aerospace|ghostty|sketchybar))"', manifest, re.M)),
            {"nikitabobko/tap/aerospace", "ghostty", "felixkratz/formulae/sketchybar"},
        )
        self.assertNotIn("brew install --cask", "\n".join(self.commands()))
        self.run_script("bootstrap")
        self.assertEqual(sum(line.startswith("make ") for line in self.commands()), 1)

    def test_migration_relinks_only_home_manager_destinations(self):
        config = self.home / ".config"
        (config / "gh").mkdir(parents=True)
        generation = Path("/nix/store/fixture-home-manager-files")
        for relative in (".zshrc", ".gitconfig", ".config/mise", ".config/gh/config.yml",
                         ".config/borders", ".config/nvim"):
            (self.home / relative).symlink_to(generation / relative)
        (config / "gh/hosts.yml").write_text("keep credentials")
        (self.home / ".zprofile").write_text("local customization")
        self.run_script("link-configs", "--from-nix", "--check", status=1)
        self.assertEqual((self.home / ".zshrc").readlink(), generation / ".zshrc")
        (self.home / ".zprofile").unlink()
        self.run_script("link-configs", "--from-nix", "--check")
        self.assertFalse(list(self.home.glob(".dotfiles-nix-links.*")))
        self.run_script("link-configs", "--from-nix")
        self.assertEqual((config / "mise/config.toml").resolve(), self.repo / "mise/config.toml")
        self.assertFalse((config / "mise").is_symlink())
        self.assertFalse((config / "borders").is_symlink())
        self.assertEqual((config / "gh/hosts.yml").read_text(), "keep credentials")
        backups = list(self.home.glob(".dotfiles-nix-links.*"))
        self.assertEqual(len(backups), 1)
        self.assertEqual((backups[0] / ".zshrc").readlink(), generation / ".zshrc")
        self.run_script("link-configs", "--from-nix")
        self.assertEqual(list(self.home.glob(".dotfiles-nix-links.*")), backups)

    def test_bootstrap_installs_binstall_before_cargo_tools(self):
        output = self.run_script("bootstrap", status=1, FAIL_BINSTALL="1")
        self.assertIn("Bootstrap failed while installing prebuilt cargo-binstall", output)
        self.assertNotIn("mise install", self.commands())
        self.run_script("bootstrap")
        commands = self.commands()
        self.assertLess(commands.index("mise install github:cargo-bins/cargo-binstall"),
                        commands.index("mise install"))
        self.assertIn("mise where github:cargo-bins/cargo-binstall", commands)

    def test_migration_rejects_generated_home_manager_files(self):
        store = self.root / "store"
        generation = store / "fixture-home-manager-files"
        generation.mkdir(parents=True)
        original = generation / ".zshrc"
        original.write_text("generated config with user changes")
        link = self.home / ".zshrc"
        link.symlink_to(original)
        script = self.repo / "scripts/link-configs.sh"
        script.write_text(script.read_text().replace("/nix/store/", f"{store}/"))
        self.run_script("link-configs", "--from-nix", status=1)
        self.assertEqual(link.readlink(), original)
        self.assertEqual(original.read_text(), "generated config with user changes")
        self.assertFalse((self.home / ".zprofile").exists())
        original.unlink()
        original.symlink_to(self.repo / "zsh/.zshrc")
        self.run_script("link-configs", "--from-nix")
        self.assertEqual(link.readlink(), self.repo / "zsh/.zshrc")

    def test_migration_uninstalls_nix_only_after_replacement_succeeds(self):
        nix = self.root / "nix"
        (nix / "store").mkdir(parents=True)
        (nix / "receipt.json").touch()
        run = self.root / "run"
        darwin = nix / "store/darwin-system"
        (darwin / "sw/bin").mkdir(parents=True)
        run.mkdir()
        (run / "current-system").symlink_to(darwin)
        self.mock("darwin-uninstaller", f'echo "darwin uninstall" >> "$LOG"\nrm "{run}/current-system"')
        shutil.copy2(self.bin / "darwin-uninstaller", darwin / "sw/bin")
        self.mock("nix-installer", f'echo "nix $*" >> "$LOG"\nrm -r "{nix}"')
        shutil.copy2(self.bin / "nix-installer", nix)
        self.mock("sudo", '"$@"')
        self.mock("zsh", 'echo "zsh login check" >> "$LOG"')
        self.mock("otool", 'if [[ "${FAIL_LINKAGE:-}" == 1 ]]; then echo "$MOCK_ROOT/nix/store/library"; fi')
        for tool in ("nvim", "gh", "rg", "aws", "duckdb", "fzf", "node", "python", "cargo", "pnpm", "uv"):
            self.mock(tool, 'test "$1" = --version')
        self.mock("tmux", 'test "$1" = -V')
        (self.bin / "brew").symlink_to(nix / "store/brew")
        library = self.bin.parent / "Library"
        library.mkdir()
        (library / "Homebrew").symlink_to(nix / "store/Homebrew")
        (self.bin.parent / ".managed_by_nix_darwin").touch()
        shims = self.home / ".local/share/mise/shims"
        shims.mkdir(parents=True)
        (shims / "node").symlink_to(run / "current-system/sw/bin/mise")
        (shims / "nixd").symlink_to(run / "current-system/sw/bin/mise")
        (shims / "custom").write_text("keep user tool")
        nixd = shims.parent / "installs/nix-nixd"
        nixd.mkdir(parents=True)
        (nixd / "2.9.3").symlink_to(nix / "store/nixd")
        data = self.bin.parent / "Cellar/existing/data"
        data.parent.mkdir(parents=True)
        data.write_text("keep")
        self.run_script("migrate-nix-to-mise", "--check")
        self.assertEqual(self.commands(), [])
        self.assertTrue((self.bin / "brew").is_symlink())
        self.assertTrue((shims / "node").is_symlink())
        self.run_script("migrate-nix-to-mise", "--remove-nix", input_text="y\n", status=1)
        self.run_script("migrate-nix-to-mise", input_text="n\n", status=1)
        self.assertEqual(self.commands(), [])
        self.run_script("migrate-nix-to-mise", input_text="y\n", status=1, FAIL_BUNDLE="1")
        self.assertNotIn("darwin uninstall", self.commands())
        self.assertNotIn("nix uninstall", self.commands())
        self.assertTrue(nix.exists())
        self.assertFalse((self.bin / "brew").is_symlink())
        self.assertFalse((library / "Homebrew").is_symlink())
        self.assertFalse(nixd.exists())
        self.assertTrue((shims / "nixd").is_symlink())
        self.assertEqual((shims / "custom").read_text(), "keep user tool")
        backup = next(self.home.glob(".dotfiles-nix-tooling.*"))
        self.assertTrue((backup / "brew").is_symlink())
        self.assertTrue((shims / "node").is_symlink())
        self.run_script("migrate-nix-to-mise", input_text="y\n", status=1, FAIL_VERIFY="1")
        self.run_script("migrate-nix-to-mise", "--remove-nix", input_text="y\n", status=1)
        self.assertNotIn("darwin uninstall", self.commands())
        self.run_script("migrate-nix-to-mise", input_text="y\n")
        self.assertTrue(nix.exists())
        self.assertTrue((run / "current-system").is_symlink())
        self.assertFalse((shims / "nixd").is_symlink())
        self.assertFalse(self.preference_file.exists())
        self.assertNotIn("brew services start felixkratz/formulae/sketchybar", self.commands())
        manifest = self.repo / "Brewfile"
        original = manifest.read_text()
        manifest.write_text(original + "\n# Changed after preparation\n")
        self.run_script("migrate-nix-to-mise", "--remove-nix", input_text="y\n", status=1)
        manifest.write_text(original)
        self.run_script("migrate-nix-to-mise", "--remove-nix", input_text="y\n", status=1, FAIL_VERIFY="1")
        self.run_script("migrate-nix-to-mise", "--remove-nix", input_text="y\n", status=1, FAIL_LINKAGE="1")
        self.assertNotIn("darwin uninstall", self.commands())
        self.run_script("migrate-nix-to-mise", "--remove-nix", input_text="y\n")
        self.assertFalse(nix.exists())
        self.assertEqual(data.read_text(), "keep")
        self.assertEqual(self.commands().count("darwin uninstall"), 1)
        self.assertEqual(self.commands().count("nix uninstall"), 1)
        self.assertTrue(self.preference_file.exists())
        self.run_script("migrate-nix-to-mise", "--remove-nix", input_text="y\n")
        self.assertEqual(self.commands().count("nix uninstall"), 1)

    def test_picker_runs_independently_and_reports_failures(self):
        shutil.copy2(self.bin / "brew-template", self.bin / "brew")
        self.run_script("install-macos-apps", input_text="\n")
        self.run_script("install-macos-apps", input_text="1 12\n", status=2)
        self.assertEqual(self.commands(), [])
        output = self.run_script(
            "install-macos-apps", input_text="1 3 6 8 8\n", status=1, FAIL_CASK="mullvad-vpn",
        )
        self.assertIn("Already installed: Discord", output)
        self.assertIn("Install failed: Mullvad VPN", output)
        self.assertEqual([line for line in self.commands() if line.startswith("brew install")], [
            "brew install --cask bitwarden", "brew install --cask mullvad-vpn",
            "brew install --cask raycast",
        ])


if __name__ == "__main__":
    unittest.main()
