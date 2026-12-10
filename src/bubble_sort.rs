/// bubble sort sort array in ascending order in place
/// and return array
pub fn bubble_sort<T: Ord>(mut arr: Vec<T>) -> Vec<T> {
    if arr.len() <= 1 {
        return arr;
    }

    let mut until = arr.len() - 1;
    while until > 0 {
        let mut sorted = true;
        for i in 0..until {
            if arr[i] > arr[i + 1] {
                arr.swap(i, i + 1);
                sorted = false;
            }
        }
        if sorted {
            break;
        }
        until -= 1;
    }
    arr
}
