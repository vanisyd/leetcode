// Definition for singly-linked list.
#[derive(PartialEq, Eq, Clone, Debug)]
pub struct ListNode {
  pub val: i32,
  pub next: Option<Box<ListNode>>
}

impl ListNode {
  #[inline]
  pub(crate) fn new(val: i32) -> Self {
    ListNode {
      next: None,
      val
    }
  }
}

pub struct Solution {}

impl Solution {
  pub fn add_two_numbers(l1: Option<Box<ListNode>>, l2: Option<Box<ListNode>>) -> Option<Box<ListNode>> {
    let mut res: Option<Box<ListNode>> = None;
    let mut carry: i32 = 0;

    let mut cur_l1_node = l1.as_ref();
    let mut cur_l2_node = l2.as_ref();
    let mut cur_node = &mut res;
    loop {
      let (l1_val, l1_is_empty) = cur_l1_node
          .map_or((0, true), |n| (n.val, false));
      let (l2_val, l2_is_empty) = cur_l2_node
          .map_or((0, true), |n| (n.val, false));
      if l1_is_empty && l2_is_empty && carry == 0 {
        break;
      }

      let val = l1_val + l2_val + carry;
      carry = val / 10;

      *cur_node = Some(Box::new(ListNode::new(val % 10)));
      if let Some(node) = cur_node {
        cur_node = &mut node.next;
      }

      cur_l1_node = cur_l1_node.and_then(|n| n.next.as_ref());
      cur_l2_node = cur_l2_node.and_then(|n| n.next.as_ref());
    }

    res
  }
}

#[cfg(test)]
mod tests {
  use crate::helper::{list_to_vec, vec_to_list};
  use crate::question::add_two_numbers_2::Solution;
  use super::*;

  #[test]
  fn example_1() {
    let l1 = vec_to_list(&[2,4,3]);
    let l2 = vec_to_list(&[5,6,4]);

    let result = Solution::add_two_numbers(l1, l2);
    assert_eq!(list_to_vec(result), vec![7,0,8]);
  }

  #[test]
  fn example_2() {
    let l1 = vec_to_list(&[0]);
    let l2 = vec_to_list(&[0]);

    let result = Solution::add_two_numbers(l1, l2);
    assert_eq!(list_to_vec(result), vec![0]);
  }

  #[test]
  fn example_3() {
    let l1 = vec_to_list(&[9,9,9,9,9,9,9]);
    let l2 = vec_to_list(&[9,9,9,9]);

    let result = Solution::add_two_numbers(l1, l2);
    assert_eq!(list_to_vec(result), vec![8,9,9,9,0,0,0,1]);
  }
}