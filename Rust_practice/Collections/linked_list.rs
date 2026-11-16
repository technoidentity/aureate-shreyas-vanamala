struct Node {
    value: i32,
    next: Option<Box<Node>>,
}

struct LinkedList {
    head: Option<Box<Node>>,
}

impl LinkedList {
    fn new() -> Self {
        Self { head: None }
    }

    // Insert at the front, transferring ownership of the old head to the new node.
    fn push(&mut self, value: i32) {
        let next = self.head.take();
        self.head = Some(Box::new(Node { value, next }));
    }
}

fn main() {
    let mut list = LinkedList::new();
    for value in [10, 20, 30] {
        list.push(value);
    }

    let mut current = list.head.as_deref();
    while let Some(node) = current {
        println!("{}", node.value);
        current = node.next.as_deref();
    }
}

#[cfg(test)]
mod tests {
    use super::LinkedList;

    fn values(list: &LinkedList) -> Vec<i32> {
        let mut result = Vec::new();
        let mut current = list.head.as_deref();
        while let Some(node) = current {
            result.push(node.value);
            current = node.next.as_deref();
        }
        result
    }

    #[test]
    fn new_list_is_empty() {
        let list = LinkedList::new();
        assert!(list.head.is_none());
    }

    #[test]
    fn push_into_empty_list_creates_head() {
        let mut list = LinkedList::new();
        list.push(10);
        let head = list.head.as_deref().expect("push creates the head");
        assert_eq!(head.value, 10);
        assert!(head.next.is_none());
    }

    #[test]
    fn repeated_pushes_prepend_without_losing_existing_nodes() {
        let mut list = LinkedList::new();
        for value in [10, 20, 30] {
            list.push(value);
        }
        assert_eq!(values(&list), vec![30, 20, 10]);
        list.push(40);
        assert_eq!(values(&list), vec![40, 30, 20, 10]);
    }
}
