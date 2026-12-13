#!/bin/sh
# Point this clone's git hooks at tools/hooks/ (run once per clone).
# Today the one hook is pre-push, which runs tools/workflow/ci.py.
root=$(git rev-parse --show-toplevel) || exit 1
git -C "$root" config core.hooksPath tools/hooks
echo "git hooks: core.hooksPath = tools/hooks (pre-push runs local CI)"
