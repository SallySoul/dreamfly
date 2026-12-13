# Managed by sally_workflow (https://github.com/SallySoul/sally_workflow): do not edit it here; change it there and run tools/workflow/sync.py.
# overfull.awk: list overfull boxes in a LaTeX log, with source file and line.
#
# Usage: awk -v limit=1 -f overfull.awk main.log
# Prints one line per overfull \hbox or \vbox larger than `limit` points:
#   <file>:<lines>: Overfull \hbox (12.3pt too wide)
# and nothing else; exits 0 either way (the Makefile decides what to do).
#
# TeX's log does not name the file in an overfull-box message, only the
# input lines. Two sources of the file name, best first:
#
# 1. Paragraph markers. Document builds add, through latexmk's -pretex,
#      \AddToHook{para/begin}{\wlog{dreamfly-par: \CurrentFilePath|\CurrentFile}}
#    so the log names the file at the start of every paragraph. An overfull
#    box "in paragraph at lines A--B" belongs to the file of the most recent
#    marker: line A is where that paragraph started. This matters because a
#    shard's last paragraph usually ends only after TeX has closed the shard
#    (at the next \section or \end{document}).
# 2. File nesting, for other boxes ("detected at line", alignments) or logs
#    without markers. TeX writes "(./path/file.tex" when it starts reading a
#    file and ")" when it stops; the innermost open file is the current one.
#    A heuristic: it assumes file names contain no spaces and that every other
#    "(" in the log is closed on the same line, which holds for LaTeX's own
#    messages.
#
# The Makefile sets max_print_line so TeX does not wrap long paths across
# lines. The typeset excerpt that follows each overfull \hbox message (up to
# the next blank line) is skipped, since text may contain unbalanced
# parentheses.

BEGIN { depth = 0; skipping = 0; parfile = "" }

# Innermost open file, or "?" if none.
function current_file(   i) {
  for (i = depth; i > 0; i--) if (stack[i] != "") return stack[i]
  return "?"
}

skipping {
  if ($0 == "") skipping = 0
  next
}

/^dreamfly-par: / {
  split(substr($0, length("dreamfly-par: ") + 1), part, "|")
  parfile = (part[1] == "" ? part[2] : part[1] "/" part[2])
  next
}

/^Overfull \\[hv]box \(/ {
  amount = $0
  sub(/^[^(]*\(/, "", amount)   # "12.3pt too wide) in paragraph ..."
  amount = amount + 0           # leading number
  if (amount > limit) {
    where = ""
    if ($0 ~ /at lines? [0-9]/) where = $NF
    msg = $0
    sub(/\).*/, ")", msg)       # "Overfull \hbox (12.3pt too wide)"
    file = ($0 ~ / in paragraph at / && parfile != "") ? parfile : current_file()
    sub(/^\.\//, "", file)
    print file ":" (where == "" ? "?" : where) ": " msg
  }
  # \hbox messages are followed by the typeset excerpt; skip it.
  if ($0 ~ /^Overfull \\hbox/) skipping = 1
  next
}

{
  line = $0
  n = length(line)
  for (i = 1; i <= n; i++) {
    c = substr(line, i, 1)
    if (c == "(") {
      rest = substr(line, i + 1)
      name = rest
      sub(/[ ()].*$/, "", name)
      # A file name: has an extension and starts like a path or a word.
      if (name ~ /\.[A-Za-z0-9]+$/ && name ~ /^(\.|\/|[A-Za-z0-9_])/) {
        stack[++depth] = name
      } else {
        stack[++depth] = ""
      }
    } else if (c == ")") {
      if (depth > 0) depth--
    }
  }
}
