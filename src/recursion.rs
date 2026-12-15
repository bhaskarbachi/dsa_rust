/// print_to print from low to high(inclusive) with incrment of 2 using recursion.
pub fn print_to(low: usize, high: usize) {
    // invalid case
    if low > high {
        return;
    }

    println!("{low}");
    print_to(low + 1, high);
}

/// double array elements from given index using recursion(inplace).
pub fn double(arr: &mut [i64]) {
    // if len is 0
    if arr.is_empty() {
        return;
    }
    // if len is 1
    if arr.len() == 1 {
        arr[0] *= 2;
        return;
    }

    // if len is more than 1
    arr[0] *= 2;
    double(&mut arr[1..]);
}

/// sum array elements using recusion (with index tracking).
pub fn sum(arr: &mut [i64], index: usize) -> i64 {
    if index >= arr.len() {
        return 0;
    }

    arr[index] + sum(arr, index + 1)
}

/// count_x retruns x's in given string.
pub fn count_x(s: &str) -> usize {
    if s.is_empty() {
        return 0;
    }
    if s.len() == 1 {
        if s.chars().next() == Some('x') {
            return 1;
        } else {
            return 0;
        }
    }

    if s.chars().next() == Some('x') {
        return 1 + count_x(&s[1..]);
    } else {
        return 0 + count_x(&s[1..]);
    }
}

// same as count_x, but with pattern matching tecnique instead of index based
pub fn count_x_v2(s: &str) -> usize {
    match s.chars().next() {
        None => 0,
        Some('x') => 1 + count_x_v2(&s[1..]),
        Some(_) => 0 + count_x_v2(&s[1..]),
    }
}

/// double_v2 is same double but with pattern matching.
pub fn double_v2(arr: &mut [i64]) {
    match arr.iter_mut().next() {
        None => return,
        Some(val) => {
            *val *= 2;
            double_v2(&mut arr[1..]);
        }
    }
}
