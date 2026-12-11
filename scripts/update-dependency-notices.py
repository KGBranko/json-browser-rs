"""Inventory locked normal/build dependencies and packaged notice paths."""

import argparse
import json
from pathlib import Path
import subprocess


ROOT = Path(__file__).resolve().parent.parent
DOCUMENT = ROOT / "docs/DEPENDENCY_NOTICES.md"
WINDOWS = "x86_64-pc-windows-msvc"
HOSTS = ["ex1/host", "ex2/host", "ex3/host", "ex4/host", "local-package"]
GUESTS = ["ex1/guest", "ex2/guest", "ex3/consumer", "ex3/provider", "ex4/guest"]


def packages(manifest, target, offline, all_features=False):
    command = [
        "cargo", "metadata", "--locked", "--format-version", "1",
        "--manifest-path", str(ROOT / manifest), "--filter-platform", target,
    ]
    if offline:
        command.append("--offline")
    if all_features:
        command.append("--all-features")
    metadata = json.loads(subprocess.check_output(command, cwd=ROOT))
    by_id = {p["id"]: p for p in metadata["packages"]}
    nodes = {n["id"]: n for n in metadata["resolve"]["nodes"]}
    seen = set()

    def visit(package_id):
        if package_id in seen:
            return
        seen.add(package_id)
        for dependency in nodes[package_id]["deps"]:
            if any(k["kind"] in (None, "build") for k in dependency["dep_kinds"]):
                visit(dependency["pkg"])

    for package_id in metadata["workspace_members"]:
        visit(package_id)
    return [by_id[k] for k in seen if by_id[k]["source"]]


def notice_files(package):
    directory = Path(package["manifest_path"]).parent
    paths = {
        p.relative_to(directory).as_posix()
        for p in directory.rglob("*")
        if p.is_file() and p.name.upper().startswith(
            ("LICENSE", "LICENCE", "COPYING", "COPYRIGHT", "NOTICE", "AUTHORS")
        )
    }
    if package["license_file"]:
        path = Path(package["license_file"])
        if not path.is_absolute():
            path = directory / path
        if not path.is_file():
            raise ValueError(f"Missing declared license file: {package['name']}")
        paths.add(path.relative_to(directory).as_posix())
    return sorted(paths)


def notice_paths(package):
    directory = Path(package["manifest_path"]).parent
    paths = notice_files(package)
    if paths:
        return ", ".join(f"`{p}`" for p in sorted(paths))
    repository = package["repository"]
    vcs_file = directory / ".cargo_vcs_info.json"
    if repository and vcs_file.is_file():
        revision = json.loads(vcs_file.read_text(encoding="utf-8"))["git"]["sha1"]
        # Some workspace crates point to a subdirectory on GitHub's main branch.
        repository = repository.partition("/tree/")[0].removesuffix(".git")
        return f"**upstream text needed** ([published source]({repository}/tree/{revision}))"
    return "**upstream text needed**"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--check", action="store_true", help="fail if inventory differs")
    args = parser.parse_args()
    inventory = {}
    configurations = [("D", "Cargo.toml", WINDOWS, False),
                      ("H", "Cargo.toml", WINDOWS, True)]
    configurations += [("H", f"experiments/{p}/Cargo.toml", WINDOWS, False) for p in HOSTS]
    configurations += [("G", f"experiments/{p}/Cargo.toml", "wasm32-unknown-unknown", False) for p in GUESTS]
    for scope, manifest, target, features in configurations:
        for package in packages(manifest, target, args.offline, features):
            key = (package["name"], package["version"])
            if not package["license"] and not package["license_file"]:
                raise ValueError(f"No declared license: {key}")
            if key not in inventory:
                inventory[key] = (package, set())
            inventory[key][1].add(scope)
    rows = [
        f"{len(inventory)} unique package/version pairs. Scope letters can overlap.",
        "", "| Package | Declared license | Scope | Packaged notice files |",
        "| --- | --- | --- | --- |",
    ]
    for (name, version), (package, scopes) in sorted(inventory.items()):
        license_expression = package["license"] or "See declared license file"
        rows.append(
            f"| [{name} {version}](https://crates.io/crates/{name}/{version}) "
            f"| `{license_expression}` | {''.join(sorted(scopes))} | {notice_paths(package)} |"
        )
    current = DOCUMENT.read_text(encoding="utf-8")
    before, rest = current.split("<!-- BEGIN GENERATED -->\n", 1)
    _, after = rest.split("<!-- END GENERATED -->", 1)
    result = before + "<!-- BEGIN GENERATED -->\n" + "\n".join(rows) + "\n<!-- END GENERATED -->" + after
    if args.check:
        if current != result:
            raise SystemExit("Dependency inventory differs; regenerate and review it.")
    else:
        DOCUMENT.write_text(result, encoding="utf-8", newline="\n")
    print(f"Dependency inventory {'checked' if args.check else 'updated'}: {len(inventory)} packages")


if __name__ == "__main__":
    main()
