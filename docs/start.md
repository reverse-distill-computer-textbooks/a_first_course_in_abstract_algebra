# Start here

Abstract algebra lets you separate the properties a calculation needs from the representation used to carry it out. This guide follows the **eighth edition (©2021)** of Fraleigh and Brand, not the 1967 first edition.

![Orbit and stabilizer of a marked square](../diagrams/square-action.svg)

## Learn by comparing structures

1. In [groups](01.md), write the operation and find the identity before making assumptions about inverses.
2. In [group actions](03.md), distinguish the transformations from the objects they move. An orbit catalogs destinations; a stabilizer catalogs transformations that leave an object alone.
3. In [field extensions](08.md), check what new root you adjoin and count the basis dimensions. The familiar real and complex numbers offer a small model for more abstract constructions.

## Symmetry labs

- [Bracelets in Python](../examples/bracelets.py) and [bracelets in Rust](../examples/bracelets.rs): count colorings up to rotations and reflections, then verify with a canonical form oracle.
- [Stabilizers in Python](../examples/stabilizers.py) and [stabilizers in Rust](../examples/stabilizers.rs): track pairs of marked positions under the same action, and compare orbit cardinalities to stabilizer sizes.
- [Commands and test ranges](../examples/README.md).

[Edition and coverage](references.md) · [Complete chapter index](../CHAPTERS.md)
