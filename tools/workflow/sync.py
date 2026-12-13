#!/usr/bin/env python3
# Managed by sally_workflow (https://github.com/SallySoul/sally_workflow):
# do not edit it here; change it there and run tools/workflow/sync.py.
"""Keep a project's managed workflow files equal to sally_workflow's.

    python3 tools/workflow/sync.py --from <path or URL> [--rev <commit>]
    python3 tools/workflow/sync.py --check
    python3 <sally_workflow>/sync/sync.py --init --from <path or URL> [--rev <commit>]
        [--name NAME] [--owner OWNER] [--components process,bibtool,tex]
        [--bib tex/bib/<name>.bib] [--check-command CMD] [--example SLOT=TEXT ...]

--from renders every managed file for this project (workflow.json), writes
them and records them in workflow.lock: the source commit, a hash of the
settings that rendering reads, and a hash of every file as written. It
refuses to overwrite a managed file that no longer matches the lock (a
local edit) or an existing file it has not written before, and prints the
diff, so the edit is taken upstream first; --force overwrites them anyway,
which the first sync of an existing project needs.

--check is offline. It fails if workflow.json's rendering settings changed
since the last sync, if a managed file is missing or differs from the hash
in the lock, or if the lock's commit is not a clean commit of the source
("-dirty": rendered from uncommitted files). CI runs it
(tools/workflow/ci.py, job `workflow`).

--init makes a new project in the git repository at --root (default: the
current directory), which must be the top of its work tree and hold none
of the files init writes. It asks for the settings that are not given as
flags (when it runs in a terminal), checks them as sync does, writes
workflow.json and the seeded files (the project's own from then on: the
root AGENTS.md, CLAUDE.md and README.md, the design_docs indexes, the
.bib, and with the tex component its companions and template shards and
documents), then syncs and prints the checks to run. The project's CI
jobs start empty: ci.py runs the common jobs until the project adds its
own under "ci": {"jobs": [...]}.

Sync writes only the files the manifest names, and removes only files
that an earlier sync wrote and that are unedited. Every path, in the
manifest or in the lock, must be a plain relative path inside the project
and not workflow.json or workflow.lock; otherwise sync writes nothing,
even with --force. It never commits, pushes or opens a PR.

Standard library only; runs under macOS's /usr/bin/python3 (3.9).

Exit status: 0 on success, 1 if --check fails or a local edit blocks a
sync, 2 for a usage or configuration error.
"""

import argparse
import difflib
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile

CONFIG = "workflow.json"
LOCK = "workflow.lock"
MANIFEST = "manifest.json"

# Placeholders take the form {{name}}, {{ex.slot}}; {{#key}}...{{/key}}
# renders its contents only if the key is set, {{^key}}...{{/key}} only
# if it is not. A section tag alone on its line takes the line with it.
# Only lower-case names are placeholders, and an unknown one is an error,
# so LaTeX in a rendered file never changes silently: {{A}}, {{\x}}, {{ a }}
# and {{}} pass through, and {{a}} stops the sync.
TAG = re.compile(r"\{\{([#^/]?)([a-z_][a-z0-9_]*(?:\.[a-z_][a-z0-9_]*)?)\}\}")
STANDALONE = re.compile(r"^[ \t]*(\{\{[#^/][a-z_][a-z0-9_.]*\}\})[ \t]*\n", re.M)

# Settings in workflow.json. "ci" is read by ci.py, and "bibtool" by
# tools/bibtool/bibtool.py at run time, apart from "bst", which chooses a
# managed file (a manifest entry's "if").
REQUIRED = ("name", "owner", "bib", "check_command", "components")
OPTIONAL = ("legacy_before", "examples", "ci", "bibtool")
BIBTOOL = {"user_agent": str, "gitlab_hosts": list, "corrections": str, "bst": bool}
RENDERING_BIBTOOL = ("bst",)
DATE = re.compile(r"^\d{4}-\d{2}-\d{2}$")
# The tex component names LaTeX macros after the project (\<name>@topic),
# and its build finds the bibliography as tex/bib/<stem>.bib.
TEX_NAME = re.compile(r"^[a-z]+$")
TEX_BIB = re.compile(r"^tex/bib/([A-Za-z0-9_-]+)\.bib$")


class Error(Exception):
    """A usage or configuration error (exit status 2)."""


def sha256(data):
    return "sha256:" + hashlib.sha256(data).hexdigest()


# --- Project -----------------------------------------------------------


def find_root(start):
    """The nearest directory at or above `start` holding workflow.json."""
    d = os.path.abspath(start)
    while True:
        if os.path.isfile(os.path.join(d, CONFIG)):
            return d
        parent = os.path.dirname(d)
        if parent == d:
            raise Error("no %s here or in a parent directory" % CONFIG)
        d = parent


def load_json(path, what):
    try:
        with open(path, encoding="utf-8") as f:
            return json.load(f)
    except FileNotFoundError:
        raise Error("%s not found: %s" % (what, path))
    except ValueError as e:
        raise Error("%s is not valid JSON (%s): %s" % (what, e, path))


def load_config(root):
    return check_config(load_json(os.path.join(root, CONFIG), CONFIG))


def check_config(config):
    if not isinstance(config, dict):
        raise Error("%s must hold an object" % CONFIG)
    for key in REQUIRED:
        if key not in config:
            raise Error("%s lacks %r" % (CONFIG, key))
    for key in config:
        if key not in REQUIRED and key not in OPTIONAL:
            raise Error("%s: unknown setting %r" % (CONFIG, key))
    for key in ("name", "owner", "bib", "check_command"):
        if not isinstance(config[key], str) or not config[key]:
            raise Error("%s: %r must be a non-empty string" % (CONFIG, key))
    lb = config.get("legacy_before")
    if lb is not None and (not isinstance(lb, str) or not DATE.match(lb)):
        raise Error("%s: legacy_before must be a date, YYYY-MM-DD" % CONFIG)
    comps = config["components"]
    if not isinstance(comps, list) or not all(isinstance(c, str) for c in comps):
        raise Error("%s: components must be a list of names" % CONFIG)
    ex = config.get("examples", {})
    if not isinstance(ex, dict) or not all(isinstance(v, str) for v in ex.values()):
        raise Error("%s: examples must map slot names to text" % CONFIG)
    check_bibtool(config)
    check_tex(config)
    return config


def check_tex(config):
    """What the tex component's files assume of the project."""
    if "tex" not in config["components"]:
        return
    if "bibtool" not in config["components"]:
        raise Error("%s: the tex component needs the bibtool component (its Makefile runs bibtool)" % CONFIG)
    if not TEX_NAME.match(config["name"]):
        raise Error(
            "%s: with the tex component, name must be lower-case letters only "
            "(it names LaTeX macros), not %r" % (CONFIG, config["name"])
        )
    if not TEX_BIB.match(config["bib"]):
        raise Error(
            "%s: with the tex component, bib must be tex/bib/<stem>.bib (the "
            "build finds it there), not %r" % (CONFIG, config["bib"])
        )


def check_bibtool(config):
    """The shape of the bibtool settings; bibtool checks their values too."""
    if "bibtool" not in config:
        return
    bt = config["bibtool"]
    if "bibtool" not in config["components"]:
        raise Error("%s: bibtool settings without the bibtool component" % CONFIG)
    if not isinstance(bt, dict):
        raise Error("%s: bibtool must be an object" % CONFIG)
    for key, value in bt.items():
        if key not in BIBTOOL:
            raise Error(
                "%s: unknown bibtool setting %r (settings: %s)"
                % (CONFIG, key, ", ".join(BIBTOOL))
            )
        if not isinstance(value, BIBTOOL[key]):
            raise Error("%s: bibtool.%s must be a %s" % (CONFIG, key, BIBTOOL[key].__name__))
    hosts = bt.get("gitlab_hosts", [])
    if not all(isinstance(h, str) and h for h in hosts):
        raise Error("%s: bibtool.gitlab_hosts must be a list of host names" % CONFIG)
    if "corrections" in bt:
        check_dest(bt["corrections"], CONFIG + " (bibtool.corrections)")


def config_hash(config):
    """Hash of the settings rendering reads: ci is left out, and of bibtool
    only what chooses files (bibtool reads the rest at run time)."""
    rendering = {k: v for k, v in config.items() if k not in ("ci", "bibtool")}
    bt = {k: v for k, v in config.get("bibtool", {}).items() if k in RENDERING_BIBTOOL}
    if bt:
        rendering["bibtool"] = bt
    text = json.dumps(rendering, sort_keys=True, separators=(",", ":"))
    return sha256(text.encode("utf-8"))


def load_lock(root):
    path = os.path.join(root, LOCK)
    if not os.path.exists(path):
        return None
    lock = load_json(path, LOCK)
    if not isinstance(lock, dict) or not isinstance(lock.get("files"), dict):
        raise Error("%s has no files table" % LOCK)
    for dest, digest in lock["files"].items():
        check_dest(dest, LOCK)
        if not isinstance(digest, str):
            raise Error("%s: the hash of %s is not a string" % (LOCK, dest))
    return lock


def dump_lock(lock):
    return (json.dumps(lock, indent=2, sort_keys=True) + "\n").encode("utf-8")


def read_bytes(path):
    """The file's bytes, None if there is none; a directory is an error."""
    if os.path.isdir(path):
        raise Error("%s is a directory, where a managed file belongs" % path)
    try:
        with open(path, "rb") as f:
            return f.read()
    except FileNotFoundError:
        return None
    except NotADirectoryError:
        raise Error("a parent of %s is a file, where a directory belongs" % path)


def inside(root, dest):
    """Refuse a path that leaves the project through a symbolic link."""
    real_root = os.path.realpath(root)
    real = os.path.realpath(os.path.join(root, dest))
    if not real.startswith(real_root + os.sep):
        raise Error("%s leads outside the project (%s)" % (dest, real))


def check_dest(dest, where="the manifest"):
    """A managed path must stay inside the project and off its settings."""
    if not isinstance(dest, str) or not dest:
        raise Error("%s names a path sync may not write: %r" % (where, dest))
    norm = os.path.normpath(dest)
    if (
        os.path.isabs(dest)
        or norm != dest
        or norm.startswith("..")
        or "\\" in dest
        or dest in (CONFIG, LOCK)
    ):
        raise Error("%s names a path sync may not write: %r" % (where, dest))


# --- Rendering ---------------------------------------------------------


def values(config, defaults):
    examples = dict(defaults)
    for slot, text in config.get("examples", {}).items():
        if slot not in defaults:
            raise Error(
                "%s: unknown example slot %r (slots: %s)"
                % (CONFIG, slot, ", ".join(sorted(defaults)))
            )
        examples[slot] = text
    v = {k: config[k] for k in ("name", "owner", "bib", "check_command")}
    v["legacy_before"] = config.get("legacy_before") or ""
    # Derived values: the .bib's name without directory or extension (as
    # \bibliography names it), and the bibliography style the tex files use.
    v["bib_stem"] = os.path.splitext(os.path.basename(config["bib"]))[0]
    bst = config.get("bibtool", {}).get("bst") is True
    v["bibtool.bst"] = "true" if bst else ""
    v["bib_style"] = "workflow-plainnat" if bst else "plainnat"
    for slot, text in examples.items():
        v["ex." + slot] = text
    return v


def render(text, v, where):
    """Fill the placeholders of `text`; an unknown one is an error."""
    text = STANDALONE.sub(r"\1", text)
    out = []
    # Stack of (key, inverted, rendering-before-this-section).
    stack = []
    emitting = [True]
    pos = 0
    for m in TAG.finditer(text):
        if emitting[-1]:
            out.append(text[pos : m.start()])
        pos = m.end()
        kind, key = m.group(1), m.group(2)
        if key not in v:
            raise Error("%s: unknown placeholder {{%s%s}}" % (where, kind, key))
        if kind in ("#", "^"):
            shown = bool(v[key]) if kind == "#" else not v[key]
            stack.append(key)
            emitting.append(emitting[-1] and shown)
        elif kind == "/":
            if not stack or stack[-1] != key:
                raise Error("%s: {{/%s}} closes no open section" % (where, key))
            stack.pop()
            emitting.pop()
        elif emitting[-1]:
            out.append(v[key])
    if stack:
        raise Error("%s: section {{#%s}} is not closed" % (where, stack[-1]))
    out.append(text[pos:])
    return "".join(out)


def render_all(source, config):
    """Every managed file for this project: {dest: bytes}."""
    manifest = load_json(os.path.join(source, MANIFEST), "the source's " + MANIFEST)
    comps = manifest["components"]
    for c in config["components"]:
        if c not in comps or comps[c].get("always"):
            raise Error(
                "%s: unknown component %r (components: %s)"
                % (CONFIG, c, ", ".join(k for k in comps if not comps[k].get("always")))
            )
    v = values(config, manifest.get("examples", {}))
    files, sources = {}, [MANIFEST]
    for name, comp in comps.items():
        if not comp.get("always") and name not in config["components"]:
            continue
        for entry in comp["files"]:
            # A destination may hold a placeholder: tex/preamble/{{name}}.sty.
            dest = render(entry["dest"], v, MANIFEST)
            check_dest(dest)
            if "if" in entry and not setting(config, entry["if"]):
                continue
            sources.append(entry["src"])
            data = read_bytes(os.path.join(source, entry["src"]))
            if data is None:
                raise Error("the source lacks %s" % entry["src"])
            if entry.get("render", True):
                data = render(data.decode("utf-8"), v, entry["src"]).encode("utf-8")
            files[dest] = data
    corrections = config.get("bibtool", {}).get("corrections")
    if corrections in files:
        raise Error("%s: bibtool.corrections names a managed file, %s" % (CONFIG, corrections))
    return files, sources


def setting(config, name):
    """The value of a manifest entry's "if": a setting such as bibtool.bst,
    which a project sets to true to receive the file."""
    section, _, key = name.partition(".")
    if section != "bibtool" or key not in RENDERING_BIBTOOL:
        raise Error("the manifest's \"if\" names no setting that chooses files: %r" % name)
    return config.get(section, {}).get(key, False) is True


# --- Source ------------------------------------------------------------


def git(args, cwd=None):
    return subprocess.run(
        ["git"] + args, cwd=cwd, check=True, capture_output=True, text=True
    ).stdout.strip()


def fetch_source(src, rev, tmp):
    """Return (directory, commit, local) for --from and --rev.

    A local checkout without --rev is read as it is; its commit is that of
    HEAD, marked "-dirty" later if a file rendering read is uncommitted.
    """
    if os.path.isdir(src) and rev is None:
        try:
            commit = git(["rev-parse", "HEAD"], cwd=src)
        except (subprocess.CalledProcessError, FileNotFoundError):
            commit = "unknown"
        return src, commit, True
    dest = os.path.join(tmp, "source")
    try:
        git(["clone", "--quiet", "--no-checkout", src, dest])
        git(["checkout", "--quiet", "--detach", rev or "HEAD"], cwd=dest)
        return dest, git(["rev-parse", "HEAD"], cwd=dest), False
    except subprocess.CalledProcessError as e:
        raise Error("cannot get %s at %s: %s" % (src, rev or "HEAD", e.stderr.strip()))


# --- Commands ----------------------------------------------------------


def diff(path, old, new):
    lines = difflib.unified_diff(
        old.decode("utf-8", "replace").splitlines(True),
        new.decode("utf-8", "replace").splitlines(True),
        "a/" + path + " (this project)",
        "b/" + path + " (sally_workflow)",
    )
    return "".join(lines)


def render_source(source, commit, local, config):
    """The managed files and the commit to record, "-dirty" if a file
    rendering read is uncommitted in a local checkout."""
    rendered, sources = render_all(source, config)
    if local and commit != "unknown":
        if git(["status", "--porcelain", "--"] + sources, cwd=source):
            commit += "-dirty"
    return rendered, commit


def sync(root, src, rev, force, out=sys.stdout):
    config = load_config(root)
    tmp = tempfile.mkdtemp(prefix="sally-sync-")
    try:
        source, commit, local = fetch_source(src, rev, tmp)
        rendered, commit = render_source(source, commit, local, config)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    return write_managed(root, config, rendered, commit, force, out)


def write_managed(root, config, rendered, commit, force, out):
    """Write the rendered managed files and the lock, unless that would
    lose local text (and --force is not given)."""
    lock = load_lock(root) or {"files": {}}
    locked = lock["files"]
    for dest in set(rendered) | set(locked):
        inside(root, dest)
    writes, removes, blocked = [], [], []
    for dest in sorted(rendered):
        new = rendered[dest]
        old = read_bytes(os.path.join(root, dest))
        if old == new:
            continue
        if old is not None and sha256(old) != locked.get(dest):
            blocked.append((dest, old, new))
        writes.append(dest)
    for dest in sorted(set(locked) - set(rendered)):
        old = read_bytes(os.path.join(root, dest))
        if old is None:
            continue
        if sha256(old) != locked[dest]:
            blocked.append((dest, old, b""))
        removes.append(dest)

    if blocked:
        for dest, old, new in blocked:
            why = "edited here" if dest in locked else "not written by sync"
            out.write("%s: %s\n%s\n" % (dest, why, diff(dest, old, new)))
        if not force:
            out.write(
                "sync: %d file(s) would lose local text; take the change to "
                "sally_workflow first, or pass --force. Nothing written.\n"
                % len(blocked)
            )
            return 1

    for dest in writes:
        path = os.path.join(root, dest)
        os.makedirs(os.path.dirname(path) or root, exist_ok=True)
        with open(path, "wb") as f:
            f.write(rendered[dest])
    for dest in removes:
        os.remove(os.path.join(root, dest))
    new_lock = {
        "rev": commit,
        "config": config_hash(config),
        "files": {d: sha256(rendered[d]) for d in sorted(rendered)},
    }
    with open(os.path.join(root, LOCK), "wb") as f:
        f.write(dump_lock(new_lock))
    out.write(
        "sync: %d managed file(s) at %s; %d written, %d removed.\n"
        % (len(rendered), commit, len(writes), len(removes))
    )
    return 0


# --- A new project -----------------------------------------------------

# What init asks for, with its defaults; "bib" defaults from the name.
INIT_COMPONENTS = "process,bibtool,tex"
INIT_CHECK_COMMAND = "python3 tools/workflow/ci.py"


def init_config(opts, ask=None):
    """workflow.json for a new project, from the flags in `opts` (a dict),
    asking `ask(prompt)` for those not given when it is set. Defaults:
    every component, bib tex/bib/<name>.bib, no project CI jobs, and with
    bibtool its user agent, an empty corrections table beside the .bib and,
    with tex, the workflow-plainnat style."""

    def value(key, prompt, default=None):
        v = opts.get(key)
        if v is None and ask is not None:
            shown = " [%s]" % default if default else ""
            v = ask("%s%s: " % (prompt, shown)).strip() or None
        if v is None:
            v = default
        if not v:
            raise Error("init needs --%s" % key.replace("_", "-"))
        return v

    name = value("name", "Project name (lower-case letters, with the tex component)")
    owner = value("owner", "Owner, as template author lines name them")
    comps = value("components", "Components", INIT_COMPONENTS)
    comps = [c.strip() for c in comps.split(",") if c.strip()]
    bib = value("bib", "Bibliography", "tex/bib/%s.bib" % name)
    config = {
        "name": name,
        "owner": owner,
        "bib": bib,
        "check_command": opts.get("check_command") or INIT_CHECK_COMMAND,
        "components": comps,
        "examples": dict(opts.get("examples") or {}),
    }
    if "bibtool" in comps:
        bib_dir = os.path.dirname(bib)
        config["bibtool"] = {
            "user_agent": "%s-bibtool/1 (Python urllib)" % name,
            "corrections": (bib_dir + "/" if bib_dir else "") + "corrections.json",
        }
        if "tex" in comps:
            config["bibtool"]["bst"] = True
    config["ci"] = {"jobs": []}
    check_config(config)
    if "process" not in comps:
        raise Error("init makes a project with the process component (its seeded "
                    "files point to workflow/); components: %s" % ", ".join(comps))
    return config


def render_seeds(source, config):
    """The seeded files of a new project: {dest: bytes}. They are rendered
    like managed files, with two more values: components.<c>, set when the
    project has component c, and corrections, the corrections table's path."""
    manifest = load_json(os.path.join(source, MANIFEST), "the source's " + MANIFEST)
    comps = manifest["components"]
    v = values(config, manifest.get("examples", {}))
    for name, comp in comps.items():
        if not comp.get("always"):
            v["components." + name] = "true" if name in config["components"] else ""
    v["corrections"] = config.get("bibtool", {}).get("corrections", "")
    files = {}
    for name, comp in comps.items():
        if not comp.get("always") and name not in config["components"]:
            continue
        for entry in comp.get("seed", []):
            dest = render(entry["dest"], v, MANIFEST)
            check_dest(dest)
            if dest in files:
                raise Error("the manifest seeds %s twice" % dest)
            data = read_bytes(os.path.join(source, entry["src"]))
            if data is None:
                raise Error("the source lacks %s" % entry["src"])
            files[dest] = render(data.decode("utf-8"), v, entry["src"]).encode("utf-8")
    return files


def format_json(value, indent=0):
    """JSON as a person would write workflow.json: an object's keys one to
    a line, a list of plain values on one line."""
    pad = "  " * indent
    if isinstance(value, dict) and value:
        items = ["%s  %s: %s" % (pad, json.dumps(k), format_json(v, indent + 1))
                 for k, v in value.items()]
        return "{\n" + ",\n".join(items) + "\n" + pad + "}"
    if isinstance(value, list) and any(isinstance(x, (dict, list)) for x in value):
        items = ["%s  %s" % (pad, format_json(x, indent + 1)) for x in value]
        return "[\n" + ",\n".join(items) + "\n" + pad + "]"
    return json.dumps(value, ensure_ascii=False)


def init(root, src, rev, opts, ask=None, out=sys.stdout):
    top = None
    try:
        top = git(["rev-parse", "--show-toplevel"], cwd=root)
    except (subprocess.CalledProcessError, FileNotFoundError, NotADirectoryError):
        pass
    if top is None or os.path.realpath(top) != os.path.realpath(root):
        raise Error("init runs at the top of a git repository (git init first): %s" % root)
    for name in (CONFIG, LOCK):
        if os.path.lexists(os.path.join(root, name)):
            raise Error("%s already holds %s: init is for a new project; "
                        "sync --from updates an existing one" % (root, name))
    config = init_config(opts, ask)
    tmp = tempfile.mkdtemp(prefix="sally-init-")
    try:
        source, commit, local = fetch_source(src, rev, tmp)
        rendered, commit = render_source(source, commit, local, config)
        seeded = render_seeds(source, config)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)
    both = sorted(set(seeded) & set(rendered))
    if both:
        raise Error("the manifest both seeds and manages %s" % ", ".join(both))
    # Every path init writes, seeded or managed, must be new, and each of its
    # parents a directory or absent: a file where a directory belongs
    # would stop the writing halfway.
    present, blocking = [], set()
    for dest in sorted(set(seeded) | set(rendered)):
        inside(root, dest)
        if os.path.lexists(os.path.join(root, dest)):
            present.append(dest)
        parent = os.path.dirname(dest)
        while parent:
            path = os.path.join(root, parent)
            if os.path.lexists(path) and not os.path.isdir(path):
                blocking.add(parent)
            parent = os.path.dirname(parent)
    if present or blocking:
        found = present + ["%s (a file where a directory belongs)" % d for d in sorted(blocking)]
        raise Error("init writes only new files, and these exist: %s. Nothing written."
                    % ", ".join(found))

    for dest in sorted(seeded):
        path = os.path.join(root, dest)
        os.makedirs(os.path.dirname(path) or root, exist_ok=True)
        with open(path, "wb") as f:
            f.write(seeded[dest])
    with open(os.path.join(root, CONFIG), "w", encoding="utf-8") as f:
        f.write(format_json(config) + "\n")
    out.write("init: wrote %s and %d seeded file(s), the project's own from now on.\n"
              % (CONFIG, len(seeded)))
    code = write_managed(root, config, rendered, commit, False, out)
    if code != 0:
        return code
    common = ["workflow"] + (["tex"] if "tex" in config["components"] else
                             ["bibtool"] if "bibtool" in config["components"] else [])
    out.write(
        "\nNext, in %s:\n"
        "  python3 tools/workflow/sync.py --check\n"
        "  python3 tools/workflow/ci.py --all\n"
        "then commit everything (init commits nothing).\n"
        "CI: ci.jobs in %s is empty, so ci.py runs the common jobs only (%s).\n"
        "Add the project's own (its tests, linters, builds) under \"ci\": {\"jobs\": [...]};\n"
        "python3 tools/workflow/ci.py --help gives the format.\n"
        % (root, CONFIG, ", ".join(common)))
    if commit.endswith("-dirty") or commit == "unknown":
        out.write("note: the lock's rev is %s, so sync --check fails until the project "
                  "syncs again from a committed source.\n" % commit)
    return 0


def check(root, out=sys.stdout):
    config = load_config(root)
    lock = load_lock(root)
    if lock is None:
        out.write("sync --check: no %s; run sync --from first.\n" % LOCK)
        return 1
    problems = []
    rev = str(lock.get("rev", ""))
    if not rev or rev.endswith("-dirty") or rev == "unknown":
        problems.append(
            "%s: rev %r is not a commit of sally_workflow; sync again from a "
            "committed source" % (LOCK, rev)
        )
    if lock.get("config") != config_hash(config):
        problems.append(
            "%s: settings changed since the last sync; run sync --from" % CONFIG
        )
    for dest, want in sorted(lock["files"].items()):
        inside(root, dest)
        data = read_bytes(os.path.join(root, dest))
        if data is None:
            problems.append("%s: missing" % dest)
        elif sha256(data) != want:
            problems.append(
                "%s: edited here; managed files change only in sally_workflow" % dest
            )
    if problems:
        for p in problems:
            out.write("sync --check: %s\n" % p)
        return 1
    out.write(
        "sync --check: %d managed file(s) match %s (%s).\n"
        % (len(lock["files"]), LOCK, lock.get("rev", "?"))
    )
    return 0


def main(argv=None):
    p = argparse.ArgumentParser(
        prog="sync.py",
        description=__doc__.split("\n\n")[0],
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=__doc__.split("\n\n", 1)[1],
    )
    mode = p.add_mutually_exclusive_group(required=True)
    mode.add_argument("--from", dest="src", metavar="PATH_OR_URL",
                      help="sally_workflow checkout or clone URL to sync from")
    mode.add_argument("--check", action="store_true",
                      help="check the managed files against workflow.lock (offline)")
    p.add_argument("--init", action="store_true",
                   help="make a new project here (with --from); see below")
    p.add_argument("--rev", help="commit of the source to use (default: its HEAD)")
    p.add_argument("--force", action="store_true",
                   help="overwrite managed files even where edited here")
    p.add_argument("--root", help="project root (default: nearest directory with "
                   "workflow.json; with --init, the current directory)")
    new = p.add_argument_group("settings of a new project (with --init)")
    new.add_argument("--name", help="the project's name")
    new.add_argument("--owner", help="its owner, as template author lines name them")
    new.add_argument("--components", help="comma-separated (default %s)" % INIT_COMPONENTS)
    new.add_argument("--bib", help="its one bibliography (default tex/bib/<name>.bib)")
    new.add_argument("--check-command", help="default %s" % INIT_CHECK_COMMAND)
    new.add_argument("--example", action="append", default=[], metavar="SLOT=TEXT",
                     help="example wording for a slot of manifest.json's examples")
    args = p.parse_args(argv)
    if args.check and (args.rev or args.force):
        p.error("--rev and --force go with --from")
    opts = {k: getattr(args, k) for k in ("name", "owner", "components", "bib", "check_command")}
    if not args.init and (any(v is not None for v in opts.values()) or args.example):
        p.error("--name, --owner, --components, --bib, --check-command and --example go with --init")
    if args.init and (args.check or args.force):
        p.error("--init goes with --from (and --rev), not --check or --force")
    try:
        if args.init:
            examples = {}
            for item in args.example:
                slot, eq, text = item.partition("=")
                if not eq or not slot:
                    raise Error("--example takes SLOT=TEXT, not %r" % item)
                examples[slot] = text
            opts["examples"] = examples
            ask = input if sys.stdin.isatty() else None
            return init(os.path.abspath(args.root or os.getcwd()), args.src, args.rev, opts, ask)
        root = os.path.abspath(args.root) if args.root else find_root(os.getcwd())
        if args.check:
            return check(root)
        return sync(root, args.src, args.rev, args.force)
    except Error as e:
        sys.stderr.write("sync: %s\n" % e)
        return 2


if __name__ == "__main__":
    sys.exit(main())
