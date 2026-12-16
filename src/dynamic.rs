use std::collections::HashMap;

/// problem: solving same sub problem again and again.
/// solution 1: memorization technique :: save results.
pub fn fib(n: i64, memo: &mut HashMap<i64, i64>) -> i64 {
    if n == 0 || n == 1 {
        return n;
    }
    if let Some(&res) = memo.get(&n) {
        return res;
    }

    let res = fib(n - 2, memo) + fib(n - 1, memo);
    memo.insert(n, res);
    res
}

/// problem: solving same sub problem again and again.
/// solution: bottom up instead of top down: instead of recurssion use loop.
pub fn fib_2(n: i64) -> i64 {
    if n == 0 {
        return n;
    }

    let mut a = 0;
    let mut b = 1;
    for _ in 1..n {
        let temp = a;
        a = b;
        // a + b
        b = temp + a;
    }
    return b;
}
