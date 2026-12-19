use std::collections::BTreeSet;
fn main() {
    for n in 3..=16i32 {
        let mut checked = 0;
        for a in 0..n {
            for b in 0..n {
                let mut orbit = BTreeSet::new();
                let mut fixed = 0;
                for r in 0..n {
                    for s in [-1, 1] {
                        let p = ((r+s*a).rem_euclid(n), (r+s*b).rem_euclid(n));
                        orbit.insert(p);
                        fixed += usize::from(p == (a,b));
                    }
                }
                assert_eq!(orbit.len() * fixed, 2 * n as usize);
                assert_eq!(fixed, if (2 * (b-a)).rem_euclid(n) == 0 {2} else {1});
                checked += 1;
            }
        }
        println!("{n} {checked}");
    }
}
