"""Orbit–stabilizer for pairs of marked vertices on a regular polygon."""
for n in range(3, 17):
    checked = 0
    for a in range(n):
        for b in range(n):
            orbit = {( (r+s*a)%n, (r+s*b)%n )
                     for r in range(n) for s in (-1, 1)}
            fixed = sum((r+s*a)%n == a and (r+s*b)%n == b
                        for r in range(n) for s in (-1, 1))
            assert len(orbit)*fixed == 2*n
            gap = (b-a)%n
            expected = 2 if (2*gap)%n == 0 else 1
            assert fixed == expected
            checked += 1
    print(n, checked)
