pub fn binary_serach<T: Ord>(arr: &[T], val: T) -> Option<usize> {
    let mut lower_index = 0;
    let mut upper_index = arr.len() - 1;

    while lower_index <= upper_index {
        let mid_index = lower_index + (upper_index - lower_index) / 2;

        match arr[mid_index].cmp(&val) {
            std::cmp::Ordering::Equal => return Some(mid_index),
            std::cmp::Ordering::Less => lower_index = mid_index + 1,
            std::cmp::Ordering::Greater => upper_index = mid_index - 1,
        }
    }

    None
}
