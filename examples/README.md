# Bracelet symmetry lab

A bead coloring is equivalent to another if rotating or flipping the
bracelet matches them. For a fixed symmetry, equal colors are required
exactly within each cycle of its position permutation. A permutation
with c cycles therefore fixes q^c colorings with q available colors.
Average these fixed-coloring counts over the 2n symmetries.

Independently enumerate every coloring and pick the least rotation
of either orientation as the representative. This slower method is
an oracle for the cycle formula. For example, with four positions
and two colors the two adjacent dark beads form a different orbit
from the two opposite dark beads, even though the color counts agree.

From this directory run:

```sh
python3 bracelets.py > /tmp/bracelets-python.out
rustc --edition=2021 -D warnings bracelets.rs -o /tmp/bracelets
/tmp/bracelets > /tmp/bracelets-rust.out
diff -u /tmp/bracelets-python.out /tmp/bracelets-rust.out
```

The programs compare both methods for 18 size/color combinations.
They use small positive bounds and are not general large-input tools.

## Orbit and stabilizer of two marked vertices

The two marks are ordered and can coincide. A reflection fixing mark a
has shift 2a, so it fixes b exactly when twice the gap is zero modulo n.
Consequently the stabilizer grows from one to two when the marks coincide,
or when they are antipodal on an even polygon. The programs verify this
prediction and the orbit-size times stabilizer-size identity for every
ordered pair on polygons of size 3 through 16.

```sh
python3 stabilizers.py > /tmp/stabilizers-python.out
rustc --edition=2021 -D warnings stabilizers.rs -o /tmp/stabilizers
/tmp/stabilizers > /tmp/stabilizers-rust.out
diff -u /tmp/stabilizers-python.out /tmp/stabilizers-rust.out
```
