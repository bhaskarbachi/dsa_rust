// do insertion sort of given array. it is inplace sort.
pub fn insertion_sort<T: Ord + Clone>(mut arr: Vec<T>) -> Vec<T> {
    for i in 1..arr.len() {
        let temp = arr[i].clone();
        let mut curr = i;
        while curr > 0 && arr[curr - 1] > temp {
            arr[curr] = arr[curr - 1].clone();
            curr -= 1;
        }
        arr[curr] = temp;
    }

    arr
}
