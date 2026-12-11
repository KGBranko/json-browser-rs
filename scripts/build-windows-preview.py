"""Build and assemble the internal default Windows GNU developer preview."""

import argparse
from datetime import datetime, timezone
import hashlib
import importlib.util
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import tomllib
import zipfile


ROOT = Path(__file__).resolve().parent.parent
TARGET = "x86_64-pc-windows-gnu"
NOTICES = ROOT / "scripts/preview/notices"
FALLBACK = {
    "accesskit@0.25.1": "accesskit",
    "accesskit_consumer@0.39.1": "accesskit",
    "accesskit_windows@0.35.1": "accesskit",
    "accesskit_winit@0.34.1": "accesskit",
    "clipboard-win@5.4.1": "clipboard-win",
    "taffy@0.11.0": "taffy",
}
EXAMPLES = ["simple-page", "hello", "scrolling", "inputs", "textarea", "controls", "dynamic",
            "reading-journal", "task-manager", "task-manager-help", "packing-list"]
DOCS = {
    "README.md": "docs/preview/README.md",
    "SECURITY.md": "SECURITY.md",
    "docs/FIRST_APPLICATION.md": "docs/FIRST_APPLICATION.md",
    "docs/JSON_FORMAT.md": "docs/JSON_FORMAT.md",
    "docs/PREVIEW-BUILD.md": "docs/BUILD_WINDOWS_PREVIEW.md",
}
SYSTEM_DLLS = set("""advapi32.dll bcrypt.dll bcryptprimitives.dll combase.dll
    dwrite.dll dwmapi.dll gdi32.dll imm32.dll kernel32.dll msvcrt.dll ntdll.dll
    ole32.dll oleaut32.dll propsys.dll rpcrt4.dll shell32.dll uiautomationcore.dll
    user32.dll userenv.dll uxtheme.dll ws2_32.dll""".split())


def output(*args):
    return subprocess.check_output(args, cwd=ROOT, text=True, encoding="utf-8").strip()


def sha256(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def copy(source, target):
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(source, target)


def dependency_notices(destination, offline):
    spec = importlib.util.spec_from_file_location(
        "dependency_notices", ROOT / "scripts/update-dependency-notices.py")
    helper = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(helper)
    upstream = json.loads((NOTICES / "upstream.json").read_text(encoding="utf-8"))
    for entry in upstream:
        if sha256(NOTICES / entry["path"]) != entry["sha256"]:
            raise ValueError(f"Vendored notice changed: {entry['path']}")
    inventory = []
    for package in sorted(helper.packages("Cargo.toml", TARGET, offline),
                          key=lambda p: (p["name"], p["version"])):
        key = f"{package['name']}@{package['version']}"
        directory = Path(package["manifest_path"]).parent
        files = helper.notice_files(package)
        if files:
            for path in files:
                copy(directory / path, destination / key / path)
            source = "published crate notice files"
        else:
            group = FALLBACK.get(key)
            if group is None:
                raise ValueError(f"Obtain and review missing upstream notices for {key}")
            vcs = json.loads((directory / ".cargo_vcs_info.json").read_text(encoding="utf-8"))
            entries = [e for e in upstream if e["path"].startswith(group + "/")]
            if not entries or any(vcs["git"]["sha1"] not in e["url"] for e in entries):
                raise ValueError(f"Upstream notice revision does not match {key}")
            files = [p.relative_to(NOTICES / group).as_posix()
                     for p in (NOTICES / group).rglob("*") if p.is_file()]
            for path in files:
                copy(NOTICES / group / path, destination / key / path)
            source = "pinned upstream texts; see upstream.json"
        inventory.append({"package": key, "license": package["license"],
                          "source": source, "files": sorted(files)})
    copy(NOTICES / "upstream.json", destination / "upstream.json")
    (destination / "inventory.json").write_text(
        json.dumps(inventory, indent=2) + "\n", encoding="utf-8")
    return len(inventory)


def rewrite_source_links(stage, revision):
    # Keep shipped links local; source-only references remain explicit GitHub links.
    source_url = f"https://github.com/KGBranko/json-browser-rs/blob/{revision}/"
    targets = {(ROOT / source).resolve(): stage / name for name, source in DOCS.items()}
    for path in stage.rglob("*"):
        relative = path.relative_to(stage).as_posix()
        if path.is_file() and relative not in DOCS:
            source = ROOT / relative
            if source.is_file():
                targets[source.resolve()] = path
    for name, original in DOCS.items():
        path = stage / name

        def replace(match):
            label, target = match.groups()
            if re.match(r"^[a-zA-Z][\w+.-]*:", target) or target.startswith("#"):
                return match[0]
            filename, separator, anchor = target.partition("#")
            source = (ROOT / original).parent.joinpath(filename).resolve()
            resolved = targets.get(source)
            if resolved is not None:
                headings = set()
                if anchor:
                    for title in re.findall(r"^#{1,6}\s+(.+)$", resolved.read_text(encoding="utf-8"), re.MULTILINE):
                        headings.add(re.sub(r"[^\w -]", "", title.lower()).replace(" ", "-"))
                if not anchor or anchor in headings:
                    local = Path(os.path.relpath(resolved, path.parent)).as_posix()
                    return f"[{label}]({local}{separator}{anchor})"
            if not source.is_relative_to(ROOT) or not source.is_file():
                raise ValueError(f"Missing/out-of-repository documentation link: {target}")
            return f"[{label}]({source_url}{source.relative_to(ROOT).as_posix()}{separator}{anchor})"

        text = path.read_text(encoding="utf-8")
        path.write_text(re.sub(r"\[([^\]\n]+)\]\(([^)\n]+)\)", replace, text),
                        encoding="utf-8", newline="\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--offline", action="store_true", help="use cached Cargo dependencies")
    parser.add_argument("--output-dir", type=Path, default=ROOT / "artifacts/preview")
    args = parser.parse_args()
    if os.name != "nt":
        raise ValueError("This bounded preview builder requires 64-bit Windows/GNU tooling")
    toolchain = tomllib.loads((ROOT / "rust-toolchain.toml").read_text())["toolchain"]["channel"]
    rustc = output("rustc", "-Vv")
    if not rustc.startswith(f"rustc {toolchain} "):
        raise ValueError(f"Use the recorded Rust {toolchain} toolchain")
    revision = output("git", "rev-parse", "HEAD")
    dirty = output("git", "status", "--porcelain", "--untracked-files=all").splitlines()
    version = tomllib.loads((ROOT / "Cargo.toml").read_text())["workspace"]["package"]["version"]
    name = f"json-browser-{version}-preview-{revision[:7]}{'-worktree' if dirty else ''}-windows-x86_64-gnu"
    out = args.output_dir.resolve()
    out.mkdir(parents=True, exist_ok=True)
    archive = out / f"{name}.zip"
    if archive.exists() or archive.with_suffix(".zip.sha256").exists():
        raise ValueError("Preview already exists; select a fresh --output-dir")
    command = ["cargo", "build", "--locked", "--release", "--target", TARGET,
               "--target-dir", "target", "-p", "json-browser", "--no-default-features"]
    if args.offline:
        command.append("--offline")
    subprocess.run(command, cwd=ROOT, check=True)
    executable = ROOT / "target" / TARGET / "release/json-browser.exe"
    objdump = shutil.which("x86_64-w64-mingw32-objdump") or shutil.which("objdump")
    if not objdump:
        raise ValueError("GNU objdump is required for the native dependency inventory")
    pe = output(objdump, "-p", str(executable))
    if "pei-x86-64" not in pe:
        raise ValueError("Expected an x86-64 PE executable")
    dlls = sorted(set(re.findall(r"DLL Name:\s*(\S+)", pe.lower(), flags=re.IGNORECASE)))
    unexpected = [dll for dll in dlls if dll not in SYSTEM_DLLS
                  and not dll.startswith(("api-ms-win-", "ext-ms-win-"))]
    if not dlls or unexpected:
        raise ValueError(f"Review unbundled non-system runtime DLLs: {unexpected}")
    with tempfile.TemporaryDirectory(prefix="preview-", dir=out) as temporary:
        stage = Path(temporary) / name
        stage.mkdir()
        copy(executable, stage / "json-browser.exe")
        for name, source in DOCS.items():
            copy(ROOT / source, stage / name)
        for authoring_file in ["schemas/page-v1.schema.json", ".vscode/settings.json"]:
            copy(ROOT / authoring_file, stage / authoring_file)
        for filename in ["LICENSE-MIT", "LICENSE-APACHE"]:
            copy(ROOT / filename, stage / filename)
        for example in EXAMPLES:
            copy(ROOT / f"examples/{example}.json", stage / f"examples/{example}.json")
        for asset in ["task-icon.png", "task-board.png"]:
            copy(ROOT / "examples/assets" / asset, stage / "examples/assets" / asset)
        copy(ROOT / "examples/serve_task_api.py", stage / "examples/serve_task_api.py")
        count = dependency_notices(stage / "licenses/dependencies", args.offline)
        rustdocs = Path(output("rustc", "--print", "sysroot")) / "share/doc/rust"
        if not (rustdocs / "COPYRIGHT-library.html").is_file():
            raise ValueError(f"Install rust-docs for Rust {toolchain} to package runtime notices")
        for filename in ["COPYRIGHT.html", "COPYRIGHT-library.html"]:
            copy(rustdocs / filename, stage / "licenses/rust" / filename)
        for path in (rustdocs / "licenses").iterdir():
            if path.is_file():
                copy(path, stage / "licenses/rust/licenses" / path.name)
        copy(NOTICES / "mingw-w64/COPYING.MinGW-w64-runtime.txt",
             stage / "licenses/mingw-w64/COPYING.MinGW-w64-runtime.txt")
        copy(NOTICES / "README.md", stage / "licenses/README.md")
        rewrite_source_links(stage, revision)
        inputs = [ROOT / p for p in ["Cargo.toml", "Cargo.lock", "rust-toolchain.toml"]]
        inputs += [p for p in (ROOT / "crates").rglob("*")
                   if p.is_file() and p.suffix in (".rs", ".toml", ".json")]
        inputs += list((ROOT / "examples").glob("*.json"))
        info = {"version": version, "git_revision": revision, "worktree_changes": dirty,
                "created_utc": datetime.now(timezone.utc).isoformat(), "target": TARGET,
                "features": [], "profile": "release", "rustc": rustc,
                "build_command": command, "executable_sha256": sha256(executable),
                "native_imports": dlls, "dependency_count": count,
                "source_inputs": {p.relative_to(ROOT).as_posix(): sha256(p) for p in sorted(inputs)}}
        (stage / "BUILD-INFO.json").write_text(json.dumps(info, indent=2) + "\n", encoding="utf-8")
        files = sorted(p for p in stage.rglob("*") if p.is_file())
        checksums = "".join(f"{sha256(p)}  {p.relative_to(stage).as_posix()}\n" for p in files)
        (stage / "SHA256SUMS").write_text(checksums, encoding="utf-8", newline="\n")
        with zipfile.ZipFile(archive, "x", compression=zipfile.ZIP_DEFLATED) as bundle:
            for path in sorted(p for p in stage.rglob("*") if p.is_file()):
                bundle.write(path, path.relative_to(stage.parent).as_posix())
    digest = sha256(archive)
    archive.with_suffix(".zip.sha256").write_text(f"{digest}  {archive.name}\n", encoding="utf-8")
    print(f"Preview: {archive}\nSHA-256: {digest}\nDependency packages: {count}")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        raise SystemExit(f"Preview build failed: {error}") from error
