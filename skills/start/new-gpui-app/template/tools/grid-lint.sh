#!/bin/zsh
# Flags spacing numbers off the 4 px grid in views.
# Usage: tools/grid-lint.sh [folder]      (default: src)
# Flags px(N) where N is not 0, 1, 2, or a multiple of 4, and GPUI's half-step
# helpers (p_0p5, gap_1p5, m_2p5, ...), which are 2, 6, and 10 px.
# Better than a number: a token (Space::LG, cx.theme().radius).
# The token files (theme.rs, grid.rs, and a design kit's tokens.rs and typography.rs) are skipped:
# type sizes like 13 and 11 are off the 4 px grid on purpose.
# Silence one line with a reason: // grid: ok <why>
set -euo pipefail
dir=${1:-${0:A:h:h}/src}
find "$dir" -name '*.rs' -not -name 'theme.rs' -not -name 'grid.rs' -not -name 'tokens.rs' -not -name 'typography.rs' -print0 | xargs -0 perl -ne '
  BEGIN { $count = 0 }
  if (!/grid: ok/ && !/^\s*\/\//) {
    my @bad;
    while (/\bpx\(\s*(-?\d+(?:\.\d*)?)\s*\)/g) {
      my $n = $1;
      push @bad, "px($n)" unless $n == 0 || $n == 1 || $n == 2 || ($n == int($n) && $n % 4 == 0);
    }
    while (/\.((?:p|px|py|pt|pb|pl|pr|m|mx|my|mt|mb|ml|mr|gap|gap_x|gap_y)_\d+p5)\(/g) { push @bad, $1 }
    if (@bad) { $count++; my $l = $_; $l =~ s/^\s+//; print "$ARGV:$.: off grid (", join(", ", @bad), "): $l"; }
  }
  close ARGV if eof;
  END { if ($count) { print "FAIL grid-lint: $count lines off the grid\n"; exit 1 } print "PASS grid-lint\n" }'
