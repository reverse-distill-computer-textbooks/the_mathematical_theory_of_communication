fn majority_error(n: u32, p: f64) -> Option<f64> {
    if n == 0 || n > 31 || n % 2 == 0 || !(0.0..=0.5).contains(&p) {
        return None;
    }
    let mut choose = 1u64;
    let mut result = 0.0;
    for k in 0..=n {
        if k > n / 2 {
            result += choose as f64 * p.powi(k as i32) * (1.0-p).powi((n-k) as i32);
        }
        if k < n {
            choose = choose * (n-k) as u64 / (k+1) as u64;
        }
    }
    Some(result)
}

fn main() {
    let p = 0.1f64;
    println!("capacity={:.6}",1.0 + p*p.log2() + (1.0-p)*(1.0-p).log2());
    for n in [1,3,5] {
        println!("n={n} rate={:.6} error={:.6}",1.0/n as f64,majority_error(n,p).unwrap());
    }
}

#[test]
fn agrees_with_weighted_paths() {
    for n in [1,3,5,7,9] {
        for i in 0..=20 {
            let p = i as f64/40.0;
            let expected: f64 = (0u32..1<<n).filter(|w| w.count_ones() > n/2)
                .map(|w| (0..n).map(|j| if w & (1<<j) == 0 {1.0-p} else {p})
                     .product::<f64>()).sum();
            assert!((expected-majority_error(n,p).unwrap()).abs() < 2e-13);
        }
    }
    assert!(majority_error(2,0.1).is_none());
}
