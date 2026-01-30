pub fn find_target(arr: &[u8], target: u8) -> Option<(usize, usize)> {
    let mut first_i: usize = 0;
    let mut second_i: usize = 1;

    let last_i = arr.len() - 1;
    while first_i <= last_i {
        let res = arr[first_i] + arr[second_i];
        if res == target {
            return Some((first_i, second_i));
        }

        if second_i == last_i {
            first_i += 1;
            if first_i == last_i {
                break;
            }
            second_i = first_i + 1;
            continue;
        }
        second_i += 1;
    }

    None
}

pub fn two_sum(nums: Vec<i32>, target: i32) -> Vec<i32> {
    let mut first_i: usize = 0;
    let mut second_i: usize = 1;

    let last_i = nums.len() - 1;
    while first_i <= last_i {
        let res = nums[first_i] + nums[second_i];
        if res == target {
            return vec![first_i as i32, second_i as i32];
        }

        if second_i == last_i {
            first_i += 1;
            if first_i == last_i {
                break;
            }
            second_i = first_i + 1;
            continue;
        }
        second_i += 1;
    }

    vec![]
}

#[cfg(test)]
mod tests {
    use super::*;

    // ===== find_target =====

    #[test]
    fn find_target_basic() {
        let arr = [1, 2, 3, 4];
        assert_eq!(find_target(&arr, 5), Some((0, 3)));
    }

    #[test]
    fn find_target_middle() {
        let arr = [1, 4, 2, 3];
        assert_eq!(find_target(&arr, 6), Some((1, 2)));
    }

    #[test]
    fn find_target_none() {
        let arr = [1, 1, 1];
        assert_eq!(find_target(&arr, 5), None);
    }

    #[test]
    fn find_target_first_pair_only() {
        let arr = [2, 7, 11, 15];
        assert_eq!(find_target(&arr, 9), Some((0, 1)));
    }

    // ===== two_sum =====

    #[test]
    fn two_sum_basic() {
        let nums = vec![2, 7, 11, 15];
        assert_eq!(two_sum(nums, 9), vec![0, 1]);
    }

    #[test]
    fn two_sum_late_pair() {
        let nums = vec![3, 2, 4];
        assert_eq!(two_sum(nums, 6), vec![1, 2]);
    }

    #[test]
    fn two_sum_duplicates() {
        let nums = vec![3, 3];
        assert_eq!(two_sum(nums, 6), vec![0, 1]);
    }

    #[test]
    fn two_sum_none() {
        let nums = vec![1, 2, 3];
        assert!(two_sum(nums, 10).is_empty());
    }
}