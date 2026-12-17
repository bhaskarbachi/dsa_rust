/// quick sort does sort array in place from given left and right indexes(inclusive).
pub fn quick_sort<T: PartialOrd + Copy>(arr: &mut [T], left_index: usize, right_index: usize) {
    // invalid or just both point to same index
    if left_index >= right_index {
        return;
    }

    //put right index value in correct place and get that index
    let pivot = partition(arr, left_index, right_index);

    // apply same to all elements (using recursion)
    //avoid under flow (happens beause of pivot-1 operation)
    if pivot > left_index {
        quick_sort(arr, left_index, pivot - 1);
    }
    quick_sort(arr, pivot + 1, right_index);
}

/// partition put the pivot(which is right index value) in correct place means
/// left side of pivot values are less and right side of values are greater than pivot.
fn partition<T: PartialOrd + Copy>(
    arr: &mut [T],
    mut left_index: usize,
    mut right_index: usize,
) -> usize {
    let pivot_index = right_index;
    let pivot = arr[pivot_index];
    right_index -= 1;

    //runs until left and right index equal or cross over
    loop {
        //run until left pointer less than pivot value
        while arr[left_index] < pivot {
            left_index += 1;
        }

        //runs until right pointer greater than pivot value
        // first condition can prevent under flow(becaue of op: -1)
        while right_index > left_index && arr[right_index] > pivot {
            right_index -= 1;
        }

        if left_index >= right_index {
            break;
        } else {
            //swap left pointer and right pointer
            arr.swap(left_index, right_index);
        }

        // after swap inrement left index
        // beacuse left side values are in correct place with current left value
        left_index += 1;
    }

    //swap pivot with left pointer
    arr.swap(left_index, pivot_index);
    left_index
}
