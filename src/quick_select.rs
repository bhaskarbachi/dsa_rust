pub fn quick_select<T: Copy + PartialOrd>(
    arr: &mut [T],
    nth_lowest: usize,
    left_index: usize,
    right_index: usize,
) -> T {
    //if two pointers are equal or cross
    if left_index >= right_index {
        return arr[left_index];
    }

    let pivot_index = partition(arr, left_index, right_index);

    // pivot_index > left_index to prevent under flow(negative vlaues)
    if nth_lowest < pivot_index && pivot_index > left_index {
        quick_select(arr, nth_lowest, left_index, pivot_index - 1)
    } else if nth_lowest > pivot_index {
        quick_select(arr, nth_lowest, pivot_index + 1, right_index)
    } else {
        arr[nth_lowest]
    }
}

fn partition<T: Copy + PartialOrd>(
    arr: &mut [T],
    mut left_index: usize,
    mut right_index: usize,
) -> usize {
    //selecting pivot
    let pivot_index = right_index;
    let pivot = arr[pivot_index];
    right_index -= 1;

    loop {
        while arr[left_index] < pivot {
            left_index += 1;
        }

        while right_index > left_index && arr[right_index] > pivot {
            right_index -= 1;
        }

        if right_index == left_index {
            break;
        }

        arr.swap(left_index, right_index);
        left_index += 1;
    }

    arr.swap(left_index, pivot_index);

    left_index
}
