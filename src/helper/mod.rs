use crate::question::add_two_numbers_2::ListNode;

pub fn vec_to_list(v: &[i32]) -> Option<Box<ListNode>> {
    let mut current = None;
    for &x in v.iter().rev() {
        let mut node = Box::new(ListNode::new(x));
        node.next = current;
        current = Some(node);
    }
    current
}

pub fn list_to_vec(mut l: Option<Box<ListNode>>) -> Vec<i32> {
    let mut out = vec![];
    while let Some(node) = l {
        out.push(node.val);
        l = node.next;
    }
    out
}