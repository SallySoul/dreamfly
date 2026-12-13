#!/usr/bin/env python3
# Managed by sally_workflow (https://github.com/SallySoul/sally_workflow):
# do not edit it here; change it there and run tools/workflow/sync.py.
"""Run this project's CI on this machine.

    python3 tools/workflow/ci.py              # the jobs this branch's changes need
    python3 tools/workflow/ci.py --all        # every job
    python3 tools/workflow/ci.py JOB ...      # these jobs
    python3 tools/workflow/ci.py --list       # which jobs would run, and stop
    python3 tools/workflow/ci.py --status     # and post the result on the pushed commit

Jobs:
  workflow   common: tools/workflow/sync.py --check; runs on every change
  tex        common, with the tex component: bibtool's unit tests,
             make -C tex check selftest, make -C tex arxiv-smoke; runs when
             tex/, tools/bibtool/ or the .bib (workflow.json's "bib") change
  bibtool    common, with the bibtool component but not tex: bibtool's
             unit tests and tools/bibtool/bibtool.py check; runs when
             tools/bibtool/, the .bib or the corrections table change
  (others)   the project's, from "ci": {"jobs": [...]} in workflow.json:
             { "name": ..., "paths": [regex, ...], "except": [regex, ...],
               "run": [shell command, ...] }
             A job runs when a changed path matches one of its `paths`
             and none of its `except` (Python regular expressions, searched
             in the path from the project root); its commands run in order
             from the project root, and the first that fails ends the job.
             A project job may not take a common job's name.

The project is the nearest directory at or above the current one that
holds workflow.json; it may be a subdirectory of its git repository, and
then only changes inside it count. --all and named jobs cannot be
combined.

"Changes" are everything since the merge base with origin/main (or
--base <rev>), uncommitted and untracked files included. It does not
fetch, so run `git fetch` first; it says if the branch is behind. A change
to workflow.json or to this runner runs every job.

Every job runs even if another fails. Output goes to build/ci/<job>.log,
and the end of a failed job's log is printed. The last line is a summary
to paste into the PR. Exit status: 0 if every job passed, 1 if one
failed, 2 for a usage or configuration error.

--status posts that result as the commit status `local-ci` (through `gh`),
so the PR shows it. It requires `gh`, a clean tree whose HEAD is pushed,
and chooses the jobs itself (or --all). If posting fails, it says so and
exits 2.

Standard library only; runs under macOS's /usr/bin/python3 (3.9).
"""

import argparse
import json
import os
import platform
import re
import shlex
import shutil
import subprocess
import sys
import time

CONFIG = "workflow.json"
RUNNER = "tools/workflow/ci.py"
# A change to one of these runs every job.
RUN_ALL = ("^workflow\\.json$", "^tools/workflow/ci\\.py$")
NAME = re.compile(r"^[a-z0-9][a-z0-9_-]*$")
# bibtool runs under macOS's system Python (3.9), so its tests run there
# when it exists.
SYSTEM_PYTHON = "/usr/bin/python3"


class Error(Exception):
    """A usage or configuration error (exit status 2)."""


class Job(object):
    def __init__(self, name, paths, except_, run):
        self.name = name
        self.paths = [re.compile(p) for p in paths]
        self.except_ = [re.compile(p) for p in except_]
        self.run = list(run)

    def wants(self, path):
        return any(p.search(path) for p in self.paths) and not any(
            e.search(path) for e in self.except_
        )


def common_jobs(config, python):
    """The jobs the runner defines. `workflow` runs on every change; `tex`
    comes with the tex component, and `bibtool` with the bibtool component
    when tex (whose job covers it) is absent."""
    py = shlex.quote(python)
    jobs = [Job("workflow", ["."], [], ["%s tools/workflow/sync.py --check" % py])]
    components = config.get("components", [])
    if not isinstance(components, list):
        raise Error("%s: components must be a list of names" % CONFIG)
    bib = config.get("bib")
    bib_paths = ["^%s$" % re.escape(bib)] if isinstance(bib, str) and bib else []
    tests_py = SYSTEM_PYTHON if os.path.exists(SYSTEM_PYTHON) else python
    tests = "%s -m unittest discover tools/bibtool" % shlex.quote(tests_py)
    if "tex" in components:
        jobs.append(Job("tex", ["^tex/", "^tools/bibtool/"] + bib_paths, [], [
            tests, "make -C tex check selftest", "make -C tex arxiv-smoke"]))
    elif "bibtool" in components:
        bt = config.get("bibtool", {})
        corrections = bt.get("corrections") if isinstance(bt, dict) else None
        extra = ["^%s$" % re.escape(corrections)] if isinstance(corrections, str) and corrections else []
        jobs.append(Job("bibtool", ["^tools/bibtool/"] + bib_paths + extra, [], [
            tests, "%s tools/bibtool/bibtool.py check" % py]))
    return jobs


def project_jobs(config):
    """The jobs workflow.json declares under ci.jobs."""
    ci = config.get("ci", {})
    if not isinstance(ci, dict):
        raise Error("%s: ci must be an object" % CONFIG)
    jobs = []
    for raw in ci.get("jobs", []):
        if not isinstance(raw, dict):
            raise Error("%s: each of ci.jobs must be an object" % CONFIG)
        unknown = set(raw) - {"name", "paths", "except", "run"}
        if unknown:
            raise Error("%s: ci job has unknown keys: %s" % (CONFIG, ", ".join(sorted(unknown))))
        name = raw.get("name")
        if not isinstance(name, str) or not NAME.match(name):
            raise Error("%s: ci job name %r must match %s" % (CONFIG, name, NAME.pattern))
        lists = {}
        for key in ("paths", "except", "run"):
            value = raw.get(key, [])
            if not isinstance(value, list) or not all(isinstance(x, str) for x in value):
                raise Error("%s: ci job %s: %s must be a list of strings" % (CONFIG, name, key))
            lists[key] = value
        if not lists["paths"] or not lists["run"]:
            raise Error("%s: ci job %s needs paths and run" % (CONFIG, name))
        try:
            jobs.append(Job(name, lists["paths"], lists["except"], lists["run"]))
        except re.error as e:
            raise Error("%s: ci job %s: bad regular expression: %s" % (CONFIG, name, e))
    return jobs


def all_jobs(config, python=sys.executable):
    common = common_jobs(config, python)
    common_names = set(j.name for j in common)
    jobs = common + project_jobs(config)
    seen = set()
    for job in jobs:
        if job.name in seen:
            if job.name in common_names:
                raise Error(
                    "%s: ci job %s is a common job, which tools/workflow/ci.py runs "
                    "itself for this project; delete the project's job of that name "
                    "from ci.jobs" % (CONFIG, job.name))
            raise Error("%s: two ci jobs are named %s" % (CONFIG, job.name))
        seen.add(job.name)
    return jobs


def select(jobs, changed, run_all=False, named=()):
    """The jobs to run, in declaration order.

    `changed` is the list of changed paths, relative to the project root.
    Named jobs win over everything else; then --all or a change to the
    runner or its configuration; then each job's own paths.
    """
    by_name = {j.name: j for j in jobs}
    if named:
        for n in named:
            if n not in by_name:
                raise Error("unknown job: %s (jobs: %s)" % (n, " ".join(by_name)))
        return [j for j in jobs if j.name in named]
    changed = [p for p in changed if p]
    if run_all or any(re.search(r, p) for r in RUN_ALL for p in changed):
        return list(jobs)
    return [j for j in jobs if any(j.wants(p) for p in changed)]


# --- Git ---------------------------------------------------------------


def git(root, *args):
    r = subprocess.run(["git"] + list(args), cwd=root, capture_output=True, text=True)
    if r.returncode != 0:
        return None
    return r.stdout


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


def changed_paths(root, base):
    """Changed paths relative to the project root, and only those inside it."""
    merge_base = git(root, "merge-base", base, "HEAD")
    if merge_base is None:
        raise Error("no merge base with %s (try --base <rev> or --all)" % base)
    tracked = git(root, "diff", "--name-only", "--relative", merge_base.strip(), "--") or ""
    untracked = git(root, "ls-files", "--others", "--exclude-standard", "--", ".") or ""
    return [p for p in (tracked + untracked).splitlines() if p]


# --- Running -----------------------------------------------------------


def run_job(root, job, log_path):
    with open(log_path, "w") as log:
        for cmd in job.run:
            log.write("+ %s\n" % cmd)
            log.flush()
            code = subprocess.run(
                cmd, shell=True, cwd=root, stdout=log, stderr=subprocess.STDOUT
            ).returncode
            if code != 0:
                log.write("(exit status %d)\n" % code)
                return False
    return True


def tail(path, n=40):
    with open(path, errors="replace") as f:
        return f.readlines()[-n:]


def main(argv=None, out=sys.stdout):
    p = argparse.ArgumentParser(
        prog="ci.py",
        description=__doc__.split("\n\n")[0],
        formatter_class=argparse.RawDescriptionHelpFormatter,
        epilog=__doc__.split("\n\n", 1)[1],
    )
    p.add_argument("jobs", nargs="*", metavar="JOB", help="run these jobs")
    p.add_argument("--all", action="store_true", help="run every job")
    p.add_argument("--list", action="store_true", help="print the jobs that would run, and stop")
    p.add_argument("--status", action="store_true",
                   help="post the result as the commit status local-ci (needs gh)")
    p.add_argument("--base", default="origin/main",
                   help="compare with the merge base with this revision (default origin/main)")
    p.add_argument("--root",
                   help="project root (default: nearest directory with workflow.json)")
    args = p.parse_args(argv)
    try:
        return run(args, out)
    except Error as e:
        sys.stderr.write("ci: %s\n" % e)
        return 2


def run(args, out):
    if args.status and args.jobs:
        raise Error("--status cannot be used with named jobs: it would pass the commit on those alone")
    if args.all and args.jobs:
        raise Error("--all cannot be used with named jobs: name the jobs, or use --all alone")
    root = os.path.abspath(args.root) if args.root else find_root(os.getcwd())
    if git(root, "rev-parse", "--show-toplevel") is None:
        raise Error("%s is not in a git repository" % root)
    cfg_path = os.path.join(root, CONFIG)
    try:
        with open(cfg_path, encoding="utf-8") as f:
            config = json.load(f)
    except (OSError, ValueError) as e:
        raise Error("cannot read %s: %s" % (cfg_path, e))
    jobs = all_jobs(config)

    changed = [] if (args.all or args.jobs) else changed_paths(root, args.base)
    chosen = select(jobs, changed, run_all=args.all, named=args.jobs)
    if args.list:
        out.write(" ".join(j.name for j in chosen) + "\n")
        return 0

    sha = (git(root, "rev-parse", "HEAD") or "").strip() or "no-commit"
    dirty = " + uncommitted changes" if (git(root, "status", "--porcelain", "--", ".") or "") else ""
    if args.status:
        if shutil.which("gh") is None:
            raise Error("--status needs gh (https://cli.github.com), which is not on PATH")
        if dirty:
            raise Error("--status needs a clean tree: commit first")
        if not (git(root, "branch", "-r", "--contains", sha) or "").strip():
            raise Error("--status needs HEAD (%s) to be pushed" % sha)
    behind = git(root, "rev-list", "--count", "HEAD..%s" % args.base)

    logs = os.path.join(root, "build", "ci")
    os.makedirs(logs, exist_ok=True)
    failed, summary = [], []
    width = max([8] + [len(j.name) + 2 for j in chosen])
    for job in chosen:
        out.write(job.name.ljust(width))
        out.flush()
        start = time.time()
        log = os.path.join(logs, job.name + ".log")
        ok = run_job(root, job, log)
        took = "%d s" % round(time.time() - start)
        if ok:
            out.write("pass  %s\n" % took)
            summary.append("%s (%s)" % (job.name, took))
        else:
            out.write("FAIL  %s  (build/ci/%s.log)\n" % (took, job.name))
            for line in tail(log):
                out.write("    " + line)
            summary.append("%s **FAILED**" % job.name)
            failed.append(job.name)

    # A job that wrote to the tree tested something other than HEAD.
    if not dirty:
        after = git(root, "status", "--short", "--", ".") or ""
        if after:
            out.write("\nnote: a job changed the working tree:\n" + after)

    result = "FAILED" if failed else "passed"
    text = ", ".join(summary) if summary else "no job needed for these changes"
    out.write("\nLocal CI %s at %s%s (%s %s): %s.\n" % (
        result, sha[:9], dirty, platform.system(), platform.machine(), text))
    if behind is not None and int(behind.strip() or 0) > 0:
        out.write("note: %s commit(s) behind %s; merge or rebase if they touch the same code.\n"
                  % (behind.strip(), args.base))

    if args.status:
        state = "failure" if failed else "success"
        ran = " ".join(j.name for j in chosen) or "no job needed"
        try:
            r = subprocess.run(
                ["gh", "api", "-X", "POST", "repos/{owner}/{repo}/statuses/%s" % sha,
                 "-f", "state=%s" % state, "-f", "context=local-ci",
                 "-f", "description=%s: %s" % (result, " ".join(failed) or ran)],
                cwd=root, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True,
            )
        except OSError as e:
            raise Error("could not run gh to post the commit status: %s" % e)
        if r.returncode != 0:
            raise Error("gh could not post the commit status local-ci (exit %d): %s"
                        % (r.returncode, r.stderr.strip()))
        out.write("posted commit status local-ci=%s on %s\n" % (state, sha[:9]))
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
