def canonical(word):
    return min(w[i:] + w[:i] for w in (word, word[::-1])
               for i in range(len(word)))


def fixed_count(n, colors, shift, sign):
    unseen = set(range(n))
    cycles = 0
    while unseen:
        j = min(unseen)
        cycles += 1
        while j in unseen:
            unseen.remove(j)
            j = (shift + sign*j) % n
    return colors**cycles


if __name__ == "__main__":
    from itertools import product
    cases = words = 0
    for n in range(3, 9):
        for q in range(1, 4):
            unique = {canonical(w) for w in product(range(q), repeat=n)}
            fixed = sum(fixed_count(n, q, r, s)
                        for r in range(n) for s in (1, -1))
            assert fixed == 2*n*len(unique)
            print(n, q, len(unique))
            cases += 1
            words += q**n
    print(f"cases={cases} words={words}")
