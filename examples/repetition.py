from math import comb, log2

def majority_error(n, p):
    if not 1 <= n <= 31 or n % 2 == 0 or not 0 <= p <= 0.5:
        raise ValueError("expected odd n in 1–31 and crossover in [0, 1/2]")
    return sum(comb(n,k) * p**k * (1-p)**(n-k) for k in range(n//2+1,n+1))

if __name__ == "__main__":
    p = 0.1
    print(f"capacity={1+p*log2(p)+(1-p)*log2(1-p):.6f}")
    for n in (1,3,5):
        print(f"n={n} rate={1/n:.6f} error={majority_error(n,p):.6f}")
