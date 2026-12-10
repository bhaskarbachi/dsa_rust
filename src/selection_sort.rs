/// inplace sort(algo is selection sort)
pub fn selection_sort<T: Clone + Ord>(mut arr: Vec<T>) -> Vec<T> {
    for i in 0..arr.len().saturating_sub(1) {
        let mut min_index = i;
        for j in i + 1..arr.len() {
            if arr[min_index] > arr[j] {
                min_index = j
            }
        }

        if min_index != i {
            arr.swap(min_index, i);
        }
    }
    arr
}
