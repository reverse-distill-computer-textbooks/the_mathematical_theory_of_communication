// Exact dyadic arithmetic with a 16-label teaching limit.
type Model = [u8; 3];
type Payload = (u128, usize); // left endpoint index, then bit length
const A: Model = [15, 4, 12];
const B: Model = [12, 12, 4];
const CONTEXTS: [usize;16] = [0,0,0,0,0,0,0,0,0,0,0,0,0,0,1,2];
const BITS: [u8;16] = [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,1];

fn probabilities(contexts: &[usize], model: Model) -> Option<Vec<u8>> {
    if contexts.len() > 16 || model.iter().any(|&p| p == 0 || p >= 16) {
        return None;
    }
    contexts.iter().map(|&k| model.get(k).copied()).collect()
}

fn interval(probs: &[u8], bits: &[u8]) -> (u128, u128, u128) {
    let d = 1u128 << (4 * probs.len());
    let (mut lo, mut hi) = (0, d);
    for (&p, &bit) in probs.iter().zip(bits) {
        let mid = lo + (hi-lo) * p as u128 / 16;
        if bit == 1 { lo = mid; } else { hi = mid; }
    }
    (lo, hi, d)
}

fn encode(contexts: &[usize], bits: &[u8], model: Model) -> Option<Payload> {
    let probs = probabilities(contexts, model)?;
    if probs.len() != bits.len() || bits.iter().any(|&bit| bit > 1) {
        return None;
    }
    let (lo, hi, d) = interval(&probs, bits);
    (0..=4*probs.len()).find_map(|width| {
        let step = d >> width;
        let code = (lo+step-1)/step;
        ((code+1)*step <= hi).then_some((code,width))
    })
}

fn decode(contexts: &[usize], (code,width): Payload, model: Model) -> Option<Vec<u8>> {
    let probs = probabilities(contexts, model)?;
    if width > 4*probs.len() || code >= 1u128 << width { return None; }
    let d = 1u128 << (4*probs.len());
    let step = d >> width;
    let point = code * step;
    let (mut lo, mut hi) = (0, d);
    let mut out = Vec::new();
    for p in probs {
        let mid = lo + (hi-lo) * p as u128 / 16;
        let bit = u8::from(point >= mid);
        out.push(bit);
        if bit == 1 { lo = mid; } else { hi = mid; }
    }
    (point + step <= hi).then_some(out)
}

fn report(label: &str, context: &[usize], bits: &[u8], model: Model) {
    let (code,width) = encode(context,bits,model).unwrap();
    assert_eq!(decode(context,(code,width),model).unwrap(),bits);
    let probs = probabilities(context,model).unwrap();
    let (lo,hi,d) = interval(&probs,bits);
    let ideal = -(((hi-lo) as f64)/(d as f64)).log2();
    let edges: Vec<_> = context.iter().zip(probs.iter().zip(bits)).filter(|&(&k,_)|k != 0).collect();
    let correct = edges.iter().filter(|(_,(&p,&b))|u8::from(p<8)==b).count();
    println!("{label} ideal={ideal:.6} payload={width} ({code:0width$b}) edges={correct}/{}",edges.len());
}

fn main() {
    let context: Vec<_> = CONTEXTS[1..].iter().copied().chain([2]).collect();
    let bits: Vec<_> = BITS[1..].iter().copied().chain([1]).collect();
    for (label, context, bits) in [("base",&CONTEXTS[..],&BITS[..]),("reweighted",&context[..],&bits[..])] {
        for (name,model) in [("A",A),("B",B)] {
            report(&format!("{label} {name}"),context,bits,model);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exhaustive() {
        for model in [A,B] {
            let probs = probabilities(&CONTEXTS,model).unwrap();
            for word in 0..(1u32 << 16) {
                let bits: [u8;16] = std::array::from_fn(|i| ((word >> i) & 1) as u8);
                let (code,width) = encode(&CONTEXTS,&bits,model).unwrap();
                assert_eq!(decode(&CONTEXTS,(code,width),model).unwrap(), bits);
                let (lo,hi,d) = interval(&probs,&bits);
                let step = d >> width;
                assert!(lo <= code*step && (code+1)*step <= hi);
                let ideal = -(((hi-lo) as f64)/(d as f64)).log2();
                assert!(ideal-1e-9 <= width as f64 && (width as f64) < ideal+2.0+1e-9);
                if width > 0 {
                    let bigger = step*2;
                    assert!(((lo+bigger-1)/bigger+1)*bigger > hi);
                }
            }
        }
    }
    #[test]
    fn mix_flip_and_invalid_payload() {
        let r = [&CONTEXTS[1..], &[2]].concat();
        let b = [&BITS[1..], &[1]].concat();
        assert_eq!(encode(&CONTEXTS,&BITS,A),Some((5,6)));
        assert_eq!(encode(&CONTEXTS,&BITS,B),Some((1,8)));
        assert_eq!(encode(&r,&b,A),Some((26,8)));
        assert_eq!(encode(&r,&b,B),Some((1,7)));
        assert_eq!(encode(&[],&[],A),Some((0,0)));
        assert_eq!(decode(&[],(0,0),A),Some(vec![]));
        assert_eq!(decode(&[0],(0,0),A),None);
    }
}
