use std::collections::BTreeSet;

fn canonical(w: &[usize]) -> Vec<usize> {
    let rev: Vec<_> = w.iter().rev().copied().collect();
    [w, rev.as_slice()].into_iter().flat_map(|word| {
        (0..word.len()).map(move |i| {
            word[i..].iter().chain(&word[..i]).copied().collect::<Vec<_>>()
        })
    }).min().unwrap()
}

fn fixed_count(n: usize, q: usize, shift: usize, sign: isize) -> usize {
    let mut visited = vec![false; n];
    let mut cycles = 0;
    for mut j in 0..n {
        if !visited[j] {
            cycles += 1;
            while !visited[j] {
                visited[j] = true;
                j = (shift as isize + sign * j as isize).rem_euclid(n as isize) as usize;
            }
        }
    }
    q.pow(cycles)
}

fn main() {
    let (mut cases, mut words) = (0, 0);
    for n in 3..=8usize {
        for q in 1..=3usize {
            let mut unique = BTreeSet::new();
            for mut number in 0..q.pow(n as u32) {
                let mut w = vec![0; n];
                for x in &mut w {
                    *x = number % q;
                    number /= q;
                }
                unique.insert(canonical(&w));
            }
            let fixed: usize = (0..n)
                .flat_map(|r| [1, -1].into_iter().map(move |s| fixed_count(n, q, r, s)))
                .sum();
            assert_eq!(fixed, 2 * n * unique.len());
            println!("{n} {q} {}", unique.len());
            cases += 1;
            words += q.pow(n as u32);
        }
    }
    println!("cases={cases} words={words}");
}
